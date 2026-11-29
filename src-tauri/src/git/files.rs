use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;

use crate::error::{Error, Result};

/// Tracked files of a repository, and a stamp of the index they were read from.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileList {
    pub stamp: String,
    /// `None` when the caller already has the list for this stamp.
    pub files: Option<Vec<String>>,
}

/// The index changes on every add, commit, checkout and merge, so its size and change
/// time say whether the tracked file list can have changed.
fn index_stamp(repo: &Path) -> String {
    let git_dir = repo.join(".git");
    let index = if git_dir.is_dir() {
        git_dir.join("index")
    } else {
        super::runner::run(repo, &["rev-parse", "--git-path", "index"])
            .map(|p| {
                let p = PathBuf::from(p.trim());
                if p.is_absolute() { p } else { repo.join(p) }
            })
            .unwrap_or_else(|_| git_dir.join("index"))
    };
    match std::fs::metadata(&index) {
        Ok(m) => {
            let modified = m
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            format!("{}-{modified}", m.len())
        }
        Err(_) => "none".into(),
    }
}

type Cached = (String, std::sync::Arc<Vec<String>>);
static CACHE: Mutex<Option<HashMap<PathBuf, Cached>>> = Mutex::new(None);

/// Every tracked file, sorted. Untracked files come from `status`, which lists each one
/// (`--untracked-files=all`), so the worktree is scanned once per refresh, not twice.
///
/// The list is read with a streaming `ls-files -z` and cached per index stamp: a refresh
/// after editing a file (index unchanged) costs a `stat` instead of listing 400 000 paths,
/// and with `known` set to the caller's stamp nothing is sent back at all.
pub fn list(repo: &Path, known: Option<&str>) -> Result<FileList> {
    let stamp = index_stamp(repo);
    if known == Some(stamp.as_str()) {
        return Ok(FileList { stamp, files: None });
    }
    let key = dunce::canonicalize(repo).unwrap_or_else(|_| repo.to_path_buf());
    if let Some((s, files)) = CACHE
        .lock()
        .ok()
        .and_then(|c| c.as_ref().and_then(|m| m.get(&key).cloned()))
        && s == stamp
    {
        return Ok(FileList {
            stamp,
            files: Some(files.as_ref().clone()),
        });
    }
    let mut files: Vec<String> = Vec::new();
    let end = super::runner::stream(repo, &["ls-files", "-z", "--cached"], &[], 0, false, |r| {
        if !r.is_empty() {
            files.push(String::from_utf8_lossy(r).into_owned());
        }
        true
    })?;
    if !end.success {
        return Err(Error::Git(end.stderr));
    }
    // ls-files prints each path once per stage during a conflict.
    files.dedup();
    if let Ok(mut c) = CACHE.lock() {
        let map = c.get_or_insert_with(HashMap::new);
        // A handful of open repositories at most; drop the rest.
        if map.len() > 8 {
            map.clear();
        }
        map.insert(key, (stamp.clone(), std::sync::Arc::new(files.clone())));
    }
    Ok(FileList {
        stamp,
        files: Some(files),
    })
}

#[cfg(test)]
mod tests {
    use super::super::runner::run;
    use super::*;
    use std::fs;

    #[test]
    fn lists_tracked_files_and_skips_unchanged_index() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        run(p, &["init", "-b", "main"]).unwrap();
        fs::write(p.join(".gitignore"), "secret.txt\n").unwrap();
        fs::write(p.join("a.txt"), "a").unwrap();
        fs::write(p.join("secret.txt"), "s").unwrap();
        run(p, &["add", "a.txt", ".gitignore"]).unwrap();
        fs::create_dir(p.join("src")).unwrap();
        fs::write(p.join("src/new.rs"), "n").unwrap();

        let first = list(p, None).unwrap();
        assert_eq!(first.files.as_deref().unwrap(), [".gitignore", "a.txt"]);

        // Editing a file leaves the index alone: the caller keeps its list.
        fs::write(p.join("a.txt"), "changed").unwrap();
        let again = list(p, Some(&first.stamp)).unwrap();
        assert!(again.files.is_none());

        // Adding a file changes the index and the list.
        std::thread::sleep(std::time::Duration::from_millis(20));
        run(p, &["add", "src/new.rs"]).unwrap();
        let after = list(p, Some(&first.stamp)).unwrap();
        assert_ne!(after.stamp, first.stamp);
        assert_eq!(
            after.files.as_deref().unwrap(),
            [".gitignore", "a.txt", "src/new.rs"]
        );
    }
}
