//! Git Doctor: looks for the problems that most often stop work, explains each one and,
//! where it is safe to, offers a fix that is shown as commands before anything runs.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Serialize;

use super::runner::{git_binary, run, run_raw, run_with_stdin};
use super::safety;
use crate::error::{Error, Result};

/// GitHub refuses files above this size; other services have similar limits.
const HARD_LIMIT: u64 = 100 * 1024 * 1024;
const WARN_LIMIT: u64 = 50 * 1024 * 1024;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Error,
    Warn,
    Info,
}

#[derive(Debug, Clone)]
enum Step {
    Git(Vec<String>),
    Delete(PathBuf),
    #[cfg_attr(not(unix), allow(dead_code))]
    MakeExecutable(PathBuf),
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    /// Stable within one repository state; the fix is looked up by it.
    pub key: String,
    /// Which check found it; the interface has the explanation for each.
    pub check: &'static str,
    pub level: Level,
    /// The file, remote, key or value the finding is about.
    pub subject: String,
    /// What the fix would run, exactly. Empty when there is no automatic fix.
    pub commands: Vec<String>,
    #[serde(skip)]
    steps: Vec<Step>,
    #[serde(skip)]
    destructive: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub findings: Vec<Finding>,
    /// Checks that ran and found nothing.
    pub passed: Vec<&'static str>,
}

const CHECKS: [&str; 10] = [
    "git",
    "identity",
    "config",
    "remotes",
    "signIn",
    "ssh",
    "largeFiles",
    "lfs",
    "state",
    "hooks",
];

struct Doctor {
    findings: Vec<Finding>,
}

impl Doctor {
    fn add(&mut self, check: &'static str, level: Level, id: &str, subject: impl Into<String>) {
        self.fix(check, level, id, subject, Vec::new(), false);
    }

    fn fix(
        &mut self,
        check: &'static str,
        level: Level,
        id: &str,
        subject: impl Into<String>,
        steps: Vec<Step>,
        destructive: bool,
    ) {
        let subject = subject.into();
        let commands = steps.iter().map(describe).collect();
        self.findings.push(Finding {
            key: format!("{id}:{subject}"),
            check,
            level,
            subject,
            commands,
            steps,
            destructive,
        });
    }
}

fn quote(arg: &str) -> String {
    if arg.is_empty() || arg.contains([' ', '"', '\'', '&', '|', '<', '>']) {
        format!("\"{}\"", arg.replace('"', "\\\""))
    } else {
        arg.to_string()
    }
}

fn describe(step: &Step) -> String {
    match step {
        Step::Git(args) => format!(
            "git {}",
            args.iter().map(|a| quote(a)).collect::<Vec<_>>().join(" ")
        ),
        Step::Delete(path) => format!("delete {}", path.display()),
        Step::MakeExecutable(path) => format!("chmod +x {}", quote(&path.to_string_lossy())),
    }
}

fn git_step(args: &[&str]) -> Step {
    Step::Git(args.iter().map(|s| s.to_string()).collect())
}

/// Lines of a git command that may legitimately fail (nothing set, no such ref).
fn lines(repo: &Path, args: &[&str]) -> Vec<String> {
    run_raw(repo, args)
        .ok()
        .filter(|o| o.status.success())
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// `git config` as (scope, key, value), in the order git reads them.
fn config(repo: &Path) -> Vec<(String, String, String)> {
    let Ok(out) = run(repo, &["config", "--list", "--show-scope", "-z"]) else {
        return Vec::new();
    };
    let mut fields = out.split('\0');
    let mut all = Vec::new();
    while let (Some(scope), Some(entry)) = (fields.next(), fields.next()) {
        let (key, value) = entry.split_once('\n').unwrap_or((entry, "true"));
        all.push((scope.to_string(), key.to_string(), value.to_string()));
    }
    all
}

/// The URL without a password or token in it, or `None` when it carries none.
fn without_secret(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    if !scheme.starts_with("http") {
        return None;
    }
    let end = rest.find('/').unwrap_or(rest.len());
    let (user, host) = rest[..end].rsplit_once('@')?;
    let token_as_user = ["ghp_", "gho_", "ghu_", "ghs_", "github_pat_", "glpat-"]
        .iter()
        .any(|p| user.starts_with(p));
    (user.contains(':') || token_as_user).then(|| format!("{scheme}://{host}{}", &rest[end..]))
}

/// Host of an http(s) remote, without user or port.
fn http_host(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let authority = rest.split('/').next()?;
    let host = authority.rsplit('@').next()?;
    Some(host.split(':').next()?.to_ascii_lowercase())
}

fn is_ssh(url: &str) -> bool {
    url.starts_with("ssh://") || (!url.contains("://") && url.contains('@') && url.contains(':'))
}

fn version_of(text: &str) -> (u32, u32) {
    let mut parts = text.split('.').map(|p| p.parse().unwrap_or(0));
    (parts.next().unwrap_or(0), parts.next().unwrap_or(0))
}

fn identity(d: &mut Doctor, entries: &[(String, String, String)]) {
    let value = |key: &str| {
        entries
            .iter()
            .rev()
            .find(|(_, k, _)| k == key)
            .map(|(_, _, v)| v.clone())
            .filter(|v| !v.trim().is_empty())
    };
    for key in ["user.name", "user.email"] {
        if value(key).is_none() {
            d.add("identity", Level::Error, "missingIdentity", key);
        }
    }
}

fn config_conflicts(d: &mut Doctor, repo: &Path, entries: &[(String, String, String)]) {
    let mut by_key: BTreeMap<&str, Vec<(&str, &str)>> = BTreeMap::new();
    for (scope, key, value) in entries {
        by_key.entry(key).or_default().push((scope, value));
    }
    // The repository silently disagreeing with the user's own settings.
    for key in ["user.email", "user.name", "core.autocrlf", "pull.rebase"] {
        let Some(values) = by_key.get(key) else {
            continue;
        };
        let global = values.iter().rev().find(|(s, _)| *s == "global");
        let local = values.iter().rev().find(|(s, _)| *s == "local");
        if let (Some((_, g)), Some((_, l))) = (global, local)
            && g != l
        {
            d.fix(
                "config",
                Level::Info,
                "overridden",
                format!("{key}: {l} / {g}"),
                vec![git_step(&["config", "--local", "--unset-all", key])],
                false,
            );
        }
    }
    let last = |key: &str| {
        by_key
            .get(key)
            .and_then(|v| v.last())
            .map(|(scope, value)| (*scope, *value))
    };
    if let (Some((_, rebase)), Some((_, ff))) = (last("pull.rebase"), last("pull.ff"))
        && rebase != "false"
        && ff == "only"
    {
        d.add(
            "config",
            Level::Warn,
            "pullContradiction",
            "pull.rebase, pull.ff",
        );
    }
    if let Some((scope, path)) = last("core.hookspath") {
        let dir = match path.strip_prefix("~/") {
            Some(rest) => dirs::home_dir().map(|h| h.join(rest)),
            None => Some(repo.join(path)),
        };
        if dir.is_some_and(|d| !d.is_dir()) && (scope == "local" || scope == "global") {
            d.fix(
                "hooks",
                Level::Warn,
                "hooksPathMissing",
                path,
                vec![git_step(&[
                    "config",
                    &format!("--{scope}"),
                    "--unset-all",
                    "core.hooksPath",
                ])],
                false,
            );
        }
    }
}

fn remotes(d: &mut Doctor, repo: &Path, signed_in: &[String], helper: bool) {
    let names = lines(repo, &["remote"]);
    if names.is_empty() {
        d.add("remotes", Level::Info, "noRemote", "");
        return;
    }
    let mut ssh = false;
    for name in &names {
        let Some(url) = lines(repo, &["remote", "get-url", name]).into_iter().next() else {
            continue;
        };
        if let Some(clean) = without_secret(&url) {
            d.fix(
                "remotes",
                Level::Error,
                "secretInUrl",
                name.clone(),
                vec![git_step(&["remote", "set-url", name, &clean])],
                false,
            );
        }
        if url.starts_with("http://") {
            d.add("remotes", Level::Warn, "insecureRemote", name.clone());
        }
        ssh |= is_ssh(&url);
        if let Some(host) = http_host(&url)
            && !helper
            && !signed_in.iter().any(|h| h.eq_ignore_ascii_case(&host))
        {
            d.add("signIn", Level::Warn, "notSignedIn", host);
        }
    }
    if ssh {
        let git_ssh = git_binary().and_then(|g| {
            // Git for Windows ships its own ssh next to git.
            g.path
                .parent()
                .and_then(Path::parent)
                .map(|root| root.join("usr").join("bin").join("ssh.exe"))
        });
        if which::which("ssh").is_err() && !git_ssh.is_some_and(|p| p.exists()) {
            d.add("ssh", Level::Error, "noSsh", "ssh");
        }
        let has_key = dirs::home_dir()
            .and_then(|h| std::fs::read_dir(h.join(".ssh")).ok())
            .is_some_and(|dir| {
                dir.flatten()
                    .any(|e| e.path().extension().is_some_and(|x| x == "pub"))
            });
        if !has_key {
            d.add("ssh", Level::Warn, "noSshKey", "~/.ssh");
        }
    }
}

/// Large files about to be committed, and large files in commits not pushed yet.
fn large_files(d: &mut Doctor, repo: &Path) -> Result<()> {
    let level = |size: u64| {
        if size > HARD_LIMIT {
            Some(Level::Error)
        } else if size > WARN_LIMIT {
            Some(Level::Warn)
        } else {
            None
        }
    };
    let status = super::status::status(repo)?;
    let paths: Vec<&str> = status.files.iter().map(|f| f.path.as_str()).collect();
    let lfs: Vec<String> = if paths.is_empty() {
        Vec::new()
    } else {
        let input = paths.join("\0");
        run_with_stdin(
            repo,
            &["check-attr", "--stdin", "-z", "filter"],
            input.as_bytes(),
        )?
        .split('\0')
        .collect::<Vec<_>>()
        .chunks(3)
        .filter(|c| c.len() == 3 && c[2] == "lfs")
        .map(|c| c[0].to_string())
        .collect()
    };
    for file in &status.files {
        if lfs.contains(&file.path) {
            continue;
        }
        let size = std::fs::metadata(repo.join(&file.path))
            .map(|m| m.len())
            .unwrap_or(0);
        if let Some(level) = level(size) {
            d.add("largeFiles", level, "largeFile", file.path.clone());
        }
    }

    // Only commits that a push would send.
    let objects = lines(
        repo,
        &[
            "rev-list",
            "--objects",
            "HEAD",
            "--not",
            "--remotes",
            "--max-count=500",
        ],
    );
    if !objects.is_empty() && !lines(repo, &["remote"]).is_empty() {
        let input = objects.join("\n") + "\n";
        let checked = run_with_stdin(
            repo,
            &[
                "cat-file",
                "--batch-check=%(objecttype) %(objectsize) %(rest)",
            ],
            input.as_bytes(),
        )?;
        for line in checked.lines() {
            let mut f = line.splitn(3, ' ');
            if f.next() != Some("blob") {
                continue;
            }
            let size: u64 = f.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            let path = f.next().unwrap_or("");
            if size > HARD_LIMIT {
                d.add("largeFiles", Level::Error, "largeInHistory", path);
            }
        }
    }
    Ok(())
}

fn lfs(d: &mut Doctor, repo: &Path, entries: &[(String, String, String)]) {
    let uses = std::fs::read_to_string(repo.join(".gitattributes"))
        .is_ok_and(|t| t.contains("filter=lfs"));
    if !uses {
        return;
    }
    let installed = run_raw(repo, &["lfs", "version"]).is_ok_and(|o| o.status.success());
    if !installed {
        d.add("lfs", Level::Error, "lfsMissing", "git-lfs");
    } else if !entries.iter().any(|(_, k, _)| k == "filter.lfs.process") {
        d.fix(
            "lfs",
            Level::Warn,
            "lfsNotSetUp",
            ".gitattributes",
            vec![git_step(&["lfs", "install", "--local"])],
            false,
        );
    }
}

/// Unfinished operations, a stale lock, a detached HEAD and a vanished upstream.
fn state(d: &mut Doctor, repo: &Path) -> Result<()> {
    let git_dir = PathBuf::from(run(repo, &["rev-parse", "--absolute-git-dir"])?.trim());
    let unfinished: [(&str, &str); 5] = [
        ("rebase-merge", "rebase"),
        ("rebase-apply", "rebase"),
        ("MERGE_HEAD", "merge"),
        ("CHERRY_PICK_HEAD", "cherry-pick"),
        ("REVERT_HEAD", "revert"),
    ];
    let busy = unfinished
        .iter()
        .find(|(file, _)| git_dir.join(file).exists());
    if let Some((_, operation)) = busy {
        d.fix(
            "state",
            Level::Warn,
            "unfinished",
            *operation,
            vec![git_step(&[operation, "--abort"])],
            true,
        );
    }
    if git_dir.join("BISECT_LOG").exists() {
        d.fix(
            "state",
            Level::Warn,
            "bisecting",
            "bisect",
            vec![git_step(&["bisect", "reset"])],
            false,
        );
    }
    let lock = git_dir.join("index.lock");
    // A fresh lock belongs to a git that is running right now.
    let stale = std::fs::metadata(&lock)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .is_some_and(|age| age.as_secs() > 60);
    if stale {
        d.fix(
            "state",
            Level::Error,
            "staleLock",
            "index.lock",
            vec![Step::Delete(lock)],
            false,
        );
    }
    let head = lines(repo, &["symbolic-ref", "--quiet", "--short", "HEAD"]);
    match head.first() {
        None if busy.is_none() && !git_dir.join("BISECT_LOG").exists() => {
            d.add("state", Level::Warn, "detached", "HEAD");
        }
        Some(branch) => {
            let track = lines(
                repo,
                &[
                    "for-each-ref",
                    "--format=%(upstream:track)",
                    &format!("refs/heads/{branch}"),
                ],
            );
            if track.first().is_some_and(|t| t == "[gone]") {
                d.fix(
                    "state",
                    Level::Warn,
                    "upstreamGone",
                    branch.clone(),
                    vec![git_step(&["branch", "--unset-upstream", branch])],
                    false,
                );
            }
        }
        None => {}
    }
    Ok(())
}

fn hooks(d: &mut Doctor, repo: &Path) {
    if cfg!(windows) {
        return;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let Some(dir) = lines(repo, &["rev-parse", "--git-path", "hooks"])
            .into_iter()
            .next()
        else {
            return;
        };
        let Ok(entries) = std::fs::read_dir(repo.join(dir)) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some() {
                continue; // `.sample` files and helpers
            }
            let executable = entry
                .metadata()
                .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0);
            if !executable && path.is_file() {
                let name = entry.file_name().to_string_lossy().into_owned();
                d.fix(
                    "hooks",
                    Level::Warn,
                    "hookNotExecutable",
                    name,
                    vec![Step::MakeExecutable(path)],
                    false,
                );
            }
        }
    }
    #[cfg(not(unix))]
    let _ = (d, repo);
}

/// Runs every check. `signed_in` holds the hosts Grafit has an account for.
pub fn examine(repo: &Path, signed_in: &[String]) -> Result<Report> {
    let mut d = Doctor {
        findings: Vec::new(),
    };
    let git = git_binary().ok_or(Error::GitNotFound)?;
    if version_of(&git.version) < (2, 38) {
        d.add("git", Level::Warn, "oldGit", git.version.clone());
    }
    let entries = config(repo);
    let helper = entries
        .iter()
        .any(|(_, k, v)| k == "credential.helper" && !v.is_empty());
    identity(&mut d, &entries);
    config_conflicts(&mut d, repo, &entries);
    remotes(&mut d, repo, signed_in, helper);
    large_files(&mut d, repo)?;
    lfs(&mut d, repo, &entries);
    state(&mut d, repo)?;
    hooks(&mut d, repo);

    let mut findings = d.findings;
    findings.sort_by(|a, b| a.level.cmp(&b.level).then_with(|| a.key.cmp(&b.key)));
    let passed = CHECKS
        .into_iter()
        .filter(|c| !findings.iter().any(|f| f.check == *c))
        .collect();
    Ok(Report { findings, passed })
}

/// Applies the fix of one finding. The repository is examined again first, so only a
/// command that is still needed (and was shown) can run.
pub fn apply(repo: &Path, key: &str, signed_in: &[String]) -> Result<()> {
    let report = examine(repo, signed_in)?;
    let finding = report
        .findings
        .into_iter()
        .find(|f| f.key == key && !f.steps.is_empty())
        .ok_or_else(|| Error::Other("This problem is no longer there.".into()))?;
    if finding.destructive {
        safety::snapshot(repo, "doctor", &[])?;
    }
    for step in finding.steps {
        match step {
            Step::Git(args) => {
                let args: Vec<&str> = args.iter().map(String::as_str).collect();
                run(repo, &args)?;
            }
            Step::Delete(path) => std::fs::remove_file(path)?,
            Step::MakeExecutable(path) => {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let mut perms = std::fs::metadata(&path)?.permissions();
                    perms.set_mode(perms.mode() | 0o111);
                    std::fs::set_permissions(&path, perms)?;
                }
                #[cfg(not(unix))]
                let _ = path;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        run(p, &["init", "-q", "-b", "main"]).unwrap();
        run(p, &["config", "user.name", "T"]).unwrap();
        run(p, &["config", "user.email", "t@x"]).unwrap();
        run(p, &["config", "commit.gpgsign", "false"]).unwrap();
        fs::write(p.join("a"), "1").unwrap();
        run(p, &["add", "."]).unwrap();
        run(p, &["commit", "-q", "-m", "init"]).unwrap();
        dir
    }

    fn keys(report: &Report) -> Vec<&str> {
        report.findings.iter().map(|f| f.key.as_str()).collect()
    }

    #[test]
    fn secrets_are_taken_out_of_urls() {
        assert_eq!(
            without_secret("https://bob:hunter2@example.com/a/b.git").unwrap(),
            "https://example.com/a/b.git"
        );
        assert_eq!(
            without_secret("https://ghp_abc123@github.com/a/b").unwrap(),
            "https://github.com/a/b"
        );
        assert!(without_secret("https://bob@example.com/a.git").is_none());
        assert!(without_secret("git@github.com:a/b.git").is_none());
        assert_eq!(
            http_host("https://u@Git.Example.com:8443/x").unwrap(),
            "git.example.com"
        );
    }

    #[test]
    fn finds_problems_and_fixes_them() {
        let d = repo();
        let p = d.path();
        run(
            p,
            &[
                "remote",
                "add",
                "origin",
                "https://bob:pw@example.com/a.git",
            ],
        )
        .unwrap();
        run(p, &["config", "core.hooksPath", "no-such-folder"]).unwrap();
        let report = examine(p, &["example.com".into()]).unwrap();
        let found = keys(&report);
        assert!(found.contains(&"secretInUrl:origin"), "{found:?}");
        assert!(
            found.contains(&"hooksPathMissing:no-such-folder"),
            "{found:?}"
        );
        assert!(report.passed.contains(&"identity"));
        let secret = report
            .findings
            .iter()
            .find(|f| f.key == "secretInUrl:origin")
            .unwrap();
        // The command that is shown does not repeat the password.
        assert!(!secret.commands[0].contains("pw@"));

        apply(p, "secretInUrl:origin", &[]).unwrap();
        apply(p, "hooksPathMissing:no-such-folder", &[]).unwrap();
        let after = examine(p, &["example.com".into()]).unwrap();
        assert!(!keys(&after).iter().any(|k| k.starts_with("secretInUrl")));
        assert!(!keys(&after).iter().any(|k| k.starts_with("hooksPath")));
        assert!(apply(p, "secretInUrl:origin", &[]).is_err());
    }

    #[test]
    fn reports_an_unfinished_merge() {
        let d = repo();
        let p = d.path();
        run(p, &["switch", "-q", "-c", "other"]).unwrap();
        fs::write(p.join("a"), "theirs").unwrap();
        run(p, &["commit", "-q", "-am", "theirs"]).unwrap();
        run(p, &["switch", "-q", "main"]).unwrap();
        fs::write(p.join("a"), "ours").unwrap();
        run(p, &["commit", "-q", "-am", "ours"]).unwrap();
        assert!(run(p, &["merge", "other"]).is_err());
        let report = examine(p, &[]).unwrap();
        assert!(keys(&report).contains(&"unfinished:merge"));
        apply(p, "unfinished:merge", &[]).unwrap();
        assert!(!keys(&examine(p, &[]).unwrap()).contains(&"unfinished:merge"));
        // Aborting threw work away, so it was saved first.
        assert_eq!(safety::list(p).unwrap()[0].operation, "doctor");
    }
}
