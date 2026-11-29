//! Settings that keep very large repositories fast: partial clone, sparse checkout,
//! FSMonitor, the untracked cache, `feature.manyFiles`, commit-graph and background
//! maintenance. Each is plain git configuration, so the command line benefits too.

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::runner::{run, run_raw};
use crate::error::{Error, Result};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScaleInfo {
    /// Files in the index.
    pub tracked_files: u64,
    /// Objects are fetched on demand (`--filter` clone).
    pub partial: Option<String>,
    pub shallow: bool,
    pub sparse: bool,
    /// Folders in the sparse checkout (cone mode).
    pub sparse_folders: Vec<String>,
    pub fsmonitor: bool,
    /// Git's built-in FSMonitor daemon runs on Windows and macOS only.
    pub fsmonitor_supported: bool,
    pub untracked_cache: bool,
    pub many_files: bool,
    pub commit_graph: bool,
    pub maintenance: bool,
    /// Grafit suggests these settings above this many files.
    pub large: bool,
}

/// Repositories with more files than this get the "make it faster" suggestion.
pub const LARGE: u64 = 50_000;

fn config_bool(repo: &Path, key: &str) -> bool {
    run_raw(repo, &["config", "--type=bool", "--get", key])
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "true")
        .unwrap_or(false)
}

fn config(repo: &Path, key: &str) -> Option<String> {
    run_raw(repo, &["config", "--get", key])
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
}

fn git_path(repo: &Path, name: &str) -> Option<std::path::PathBuf> {
    let out = run(repo, &["rev-parse", "--git-path", name]).ok()?;
    let p = std::path::PathBuf::from(out.trim());
    Some(if p.is_absolute() { p } else { repo.join(p) })
}

fn count_index(repo: &Path) -> u64 {
    let mut n = 0u64;
    let _ = super::runner::stream(repo, &["ls-files", "-z"], &[], 0, false, |r| {
        if !r.is_empty() {
            n += 1;
        }
        true
    });
    n
}

pub fn info(repo: &Path) -> Result<ScaleInfo> {
    let tracked_files = count_index(repo);
    let partial = config(repo, "remote.origin.partialclonefilter")
        .or_else(|| config(repo, "extensions.partialclone").map(|_| "partial".to_string()));
    let shallow = run(repo, &["rev-parse", "--is-shallow-repository"])
        .map(|s| s.trim() == "true")
        .unwrap_or(false);
    let sparse = config_bool(repo, "core.sparseCheckout");
    let sparse_folders = if sparse {
        run(repo, &["sparse-checkout", "list"])
            .map(|s| s.lines().map(str::to_string).collect())
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let commit_graph = git_path(repo, "objects/info/commit-graph").is_some_and(|p| p.exists())
        || git_path(repo, "objects/info/commit-graphs").is_some_and(|p| p.exists());
    let maintenance = run_raw(
        repo,
        &["config", "--global", "--get-all", "maintenance.repo"],
    )
    .ok()
    .map(|o| {
        let me = dunce::canonicalize(repo).unwrap_or_else(|_| repo.to_path_buf());
        String::from_utf8_lossy(&o.stdout)
            .lines()
            .any(|l| dunce::canonicalize(l.trim()).is_ok_and(|p| p == me))
    })
    .unwrap_or(false);
    Ok(ScaleInfo {
        tracked_files,
        partial,
        shallow,
        sparse,
        sparse_folders,
        fsmonitor: config_bool(repo, "core.fsmonitor"),
        fsmonitor_supported: cfg!(any(windows, target_os = "macos")),
        untracked_cache: config_bool(repo, "core.untrackedCache"),
        many_files: config_bool(repo, "feature.manyFiles"),
        commit_graph,
        maintenance,
        large: tracked_files > LARGE,
    })
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScaleSettings {
    pub fsmonitor: bool,
    pub untracked_cache: bool,
    pub many_files: bool,
    pub commit_graph: bool,
    pub maintenance: bool,
}

fn set_bool(repo: &Path, key: &str, on: bool) -> Result<()> {
    if on {
        run(repo, &["config", key, "true"])?;
    } else {
        // Unset; exit code 5 means it was not set, which is fine.
        let _ = run_raw(repo, &["config", "--unset", key]);
    }
    Ok(())
}

/// Applies the settings. Turning on commit-graph writes it now and keeps it current on
/// every fetch; turning on maintenance registers the repository for git's scheduled
/// background tasks (prefetch, commit-graph, loose objects, incremental repack).
pub fn apply(repo: &Path, s: &ScaleSettings) -> Result<ScaleInfo> {
    if s.fsmonitor && !cfg!(any(windows, target_os = "macos")) {
        return Err(Error::Other(
            "Git's FSMonitor runs on Windows and macOS. On Linux the untracked cache gives most of the gain.".into(),
        ));
    }
    set_bool(repo, "core.fsmonitor", s.fsmonitor)?;
    set_bool(repo, "core.untrackedCache", s.untracked_cache)?;
    set_bool(repo, "feature.manyFiles", s.many_files)?;
    set_bool(repo, "fetch.writeCommitGraph", s.commit_graph)?;
    if s.commit_graph {
        run(
            repo,
            &["commit-graph", "write", "--reachable", "--changed-paths"],
        )?;
    }
    if s.untracked_cache || s.many_files {
        // Rebuild the index in the faster format right away (version 4, untracked cache).
        let _ = run(repo, &["update-index", "--index-version", "4"]);
        if s.untracked_cache {
            let _ = run(repo, &["update-index", "--untracked-cache"]);
        }
    }
    let registered = info(repo)?.maintenance;
    if s.maintenance && !registered {
        // `start` also installs the OS scheduler entry; registering is enough when that
        // is not possible (some Linux setups without systemd user units).
        if run(repo, &["maintenance", "start"]).is_err() {
            run(repo, &["maintenance", "register"])?;
        }
    } else if !s.maintenance && registered {
        let _ = run(repo, &["maintenance", "unregister"]);
    }
    info(repo)
}

fn check_folder(f: &str) -> Result<()> {
    if f.is_empty() || f.starts_with('-') || f.contains("..") {
        return Err(Error::Other(format!("Invalid folder: {f}")));
    }
    Ok(())
}

/// Checks out only `folders` (and the files at the top level). An empty list turns
/// sparse checkout off and brings every file back.
pub fn sparse_set(repo: &Path, folders: &[String]) -> Result<ScaleInfo> {
    if folders.is_empty() {
        run(repo, &["sparse-checkout", "disable"])?;
        return info(repo);
    }
    for f in folders {
        check_folder(f)?;
    }
    let mut args = vec!["sparse-checkout", "set", "--cone", "--"];
    args.extend(folders.iter().map(String::as_str));
    run(repo, &args)?;
    info(repo)
}

/// Top-level folders of the current commit, for picking a sparse checkout. Read from the
/// commit, so folders that are not checked out are listed too.
pub fn folders(repo: &Path, parent: Option<&str>) -> Result<Vec<String>> {
    let spec = match parent.filter(|p| !p.is_empty()) {
        Some(p) => {
            check_folder(p)?;
            format!("HEAD:{p}")
        }
        None => "HEAD".to_string(),
    };
    let out = run(repo, &["ls-tree", "-d", "-z", "--name-only", &spec])?;
    let prefix = parent
        .map(|p| format!("{}/", p.trim_end_matches('/')))
        .unwrap_or_default();
    Ok(out
        .split('\0')
        .filter(|s| !s.is_empty())
        .map(|s| format!("{prefix}{s}"))
        .collect())
}

/// Turns a shallow clone into a full one.
pub fn unshallow(repo: &Path, envs: &[(String, String)]) -> Result<ScaleInfo> {
    let out =
        super::runner::run_with_progress(repo, &["fetch", "--progress", "--unshallow"], envs)?;
    if !out.status.success() {
        return Err(Error::Git(super::sync::explain(
            String::from_utf8_lossy(&out.stderr).trim(),
        )));
    }
    info(repo)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn repo() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        let p = d.path();
        run(p, &["init", "-q", "-b", "main"]).unwrap();
        run(p, &["config", "user.name", "T"]).unwrap();
        run(p, &["config", "user.email", "t@x"]).unwrap();
        run(p, &["config", "commit.gpgsign", "false"]).unwrap();
        for dir in ["app", "docs", "lib/core"] {
            fs::create_dir_all(p.join(dir)).unwrap();
            fs::write(p.join(dir).join("f.txt"), dir).unwrap();
        }
        fs::write(p.join("README"), "r").unwrap();
        run(p, &["add", "."]).unwrap();
        run(p, &["commit", "-q", "-m", "init"]).unwrap();
        d
    }

    #[test]
    fn reports_and_applies_settings() {
        let d = repo();
        let p = d.path();
        let i = info(p).unwrap();
        assert_eq!(i.tracked_files, 4);
        assert!(!i.large && !i.commit_graph && !i.untracked_cache && !i.shallow && !i.sparse);

        let i = apply(
            p,
            &ScaleSettings {
                fsmonitor: false,
                untracked_cache: true,
                many_files: true,
                commit_graph: true,
                maintenance: false,
            },
        )
        .unwrap();
        assert!(i.untracked_cache && i.many_files && i.commit_graph);
        assert_eq!(
            run(p, &["config", "fetch.writeCommitGraph"])
                .unwrap()
                .trim(),
            "true"
        );

        let i = apply(
            p,
            &ScaleSettings {
                fsmonitor: false,
                untracked_cache: false,
                many_files: false,
                commit_graph: false,
                maintenance: false,
            },
        )
        .unwrap();
        assert!(!i.untracked_cache && !i.many_files);
    }

    #[test]
    fn sparse_checkout_round_trip() {
        let d = repo();
        let p = d.path();
        assert_eq!(folders(p, None).unwrap(), ["app", "docs", "lib"]);
        assert_eq!(folders(p, Some("lib")).unwrap(), ["lib/core"]);

        let i = sparse_set(p, &["app".into(), "lib/core".into()]).unwrap();
        assert!(i.sparse);
        assert_eq!(i.sparse_folders, ["app", "lib/core"]);
        assert!(p.join("app/f.txt").exists() && p.join("README").exists());
        assert!(
            !p.join("docs/f.txt").exists(),
            "docs is outside the sparse checkout"
        );

        let i = sparse_set(p, &[]).unwrap();
        assert!(!i.sparse);
        assert!(p.join("docs/f.txt").exists());
        assert!(sparse_set(p, &["../x".into()]).is_err());
    }

    #[test]
    fn partial_and_shallow_clones_are_detected() {
        let src = repo();
        let url = format!("file://{}", src.path().to_string_lossy().replace('\\', "/"));
        let parent = tempfile::tempdir().unwrap();
        let info_of = |opts: super::super::repo::CloneOptions, name: &str| {
            let dir = parent.path().join(name);
            fs::create_dir_all(&dir).unwrap();
            let r = super::super::repo::clone_with(&url, &dir, &[], &opts).unwrap();
            info(Path::new(&r.path)).unwrap()
        };
        let i = info_of(
            super::super::repo::CloneOptions {
                filter: Some("blob:none".into()),
                ..Default::default()
            },
            "partial",
        );
        assert_eq!(i.partial.as_deref(), Some("blob:none"));
        let i = info_of(
            super::super::repo::CloneOptions {
                depth: Some(1),
                sparse: true,
                ..Default::default()
            },
            "shallow",
        );
        assert!(i.shallow && i.sparse);
    }
}
