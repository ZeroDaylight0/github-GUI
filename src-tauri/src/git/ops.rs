//! Everyday operations beyond committing: staging, discarding, undo, revert,
//! cherry-pick, reset, tags, stash actions and remotes.

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::history::{DIFF_LIMIT, Diff};
use super::runner::{run, run_raw, run_with_stdin};
use crate::error::{Error, Result};

/// Object ids and refs coming from the UI must never be parsed as options.
fn check_arg(value: &str, what: &str) -> Result<()> {
    if value.is_empty() || value.starts_with('-') || value.contains(['\n', '\0']) {
        return Err(Error::Other(format!("Invalid {what}: {value}")));
    }
    Ok(())
}

fn pathspec(files: &[String]) -> Vec<u8> {
    let mut buf = Vec::new();
    for f in files {
        buf.extend_from_slice(f.as_bytes());
        buf.push(0);
    }
    buf
}

pub fn stage(repo: &Path, files: &[String]) -> Result<()> {
    if files.is_empty() {
        return Ok(());
    }
    run_with_stdin(
        repo,
        &["add", "-A", "--pathspec-from-file=-", "--pathspec-file-nul"],
        &pathspec(files),
    )?;
    Ok(())
}

pub fn unstage(repo: &Path, files: &[String]) -> Result<()> {
    if files.is_empty() {
        return Ok(());
    }
    let unborn = !run_raw(repo, &["rev-parse", "--verify", "--quiet", "HEAD"])?
        .status
        .success();
    let args: &[&str] = if unborn {
        &[
            "rm",
            "--cached",
            "-r",
            "-q",
            "--pathspec-from-file=-",
            "--pathspec-file-nul",
        ]
    } else {
        &[
            "restore",
            "--staged",
            "--pathspec-from-file=-",
            "--pathspec-file-nul",
        ]
    };
    run_with_stdin(repo, args, &pathspec(files))?;
    Ok(())
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscardItem {
    pub path: String,
    pub untracked: bool,
}

/// Throws away local changes. Untracked files are deleted, tracked files go back to HEAD.
pub fn discard(repo: &Path, items: &[DiscardItem]) -> Result<()> {
    let (untracked, tracked): (Vec<_>, Vec<_>) = items.iter().partition(|i| i.untracked);
    let tracked: Vec<String> = tracked.into_iter().map(|i| i.path.clone()).collect();
    let untracked: Vec<String> = untracked.into_iter().map(|i| i.path.clone()).collect();
    if !tracked.is_empty() {
        run_with_stdin(
            repo,
            &[
                "restore",
                "--source=HEAD",
                "--staged",
                "--worktree",
                "--pathspec-from-file=-",
                "--pathspec-file-nul",
            ],
            &pathspec(&tracked),
        )?;
    }
    for f in &untracked {
        check_arg(f, "path")?;
        run(repo, &["clean", "-f", "-q", "--", f])?;
    }
    Ok(())
}

/// Diff of a pending change against HEAD (or the empty tree for new files).
pub fn worktree_diff(repo: &Path, file: &str, untracked: bool, full: bool) -> Result<Diff> {
    let text = if untracked {
        // `--no-index` exits with 1 when files differ, which is the normal case here.
        let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
        let out = run_raw(repo, &["diff", "--no-index", "--", null, file])?;
        String::from_utf8_lossy(&out.stdout).into_owned()
    } else {
        let has_head = run_raw(repo, &["rev-parse", "--verify", "--quiet", "HEAD"])?
            .status
            .success();
        if has_head {
            run(repo, &["diff", "-M", "HEAD", "--", file])?
        } else {
            run(repo, &["diff", "--cached", "--", file])?
        }
    };
    let binary = text.contains("\nBinary files ") || text.starts_with("Binary files ");
    if !full && text.len() > DIFF_LIMIT {
        let mut cut = DIFF_LIMIT;
        while !text.is_char_boundary(cut) {
            cut -= 1;
        }
        return Ok(Diff {
            text: text[..cut].to_string(),
            truncated: true,
            binary,
        });
    }
    Ok(Diff {
        text,
        truncated: false,
        binary,
    })
}

/// Undoes the last commit but keeps its changes in the working tree.
pub fn undo_last_commit(repo: &Path) -> Result<()> {
    let has_parent = run_raw(repo, &["rev-parse", "--verify", "--quiet", "HEAD~1"])?
        .status
        .success();
    if has_parent {
        run(repo, &["reset", "--soft", "HEAD~1"])?;
    } else {
        // The very first commit: drop the branch ref, keep the index.
        run(repo, &["update-ref", "-d", "HEAD"])?;
    }
    Ok(())
}

/// Changes the message of the last commit (and adds what is staged).
pub fn amend_message(repo: &Path, message: &str) -> Result<()> {
    if message.trim().is_empty() {
        return Err(Error::Other("Commit message is empty".into()));
    }
    run_with_stdin(
        repo,
        &["commit", "--amend", "-q", "-F", "-"],
        message.as_bytes(),
    )?;
    Ok(())
}

pub fn revert(repo: &Path, oid: &str) -> Result<()> {
    check_arg(oid, "commit")?;
    let parents = run(repo, &["rev-list", "--parents", "-n1", oid])?;
    let is_merge = parents.split_whitespace().count() > 2;
    if is_merge {
        run(repo, &["revert", "--no-edit", "-m", "1", oid])?;
    } else {
        run(repo, &["revert", "--no-edit", oid])?;
    }
    Ok(())
}

pub fn cherry_pick(repo: &Path, oid: &str) -> Result<()> {
    check_arg(oid, "commit")?;
    run(repo, &["cherry-pick", oid])?;
    Ok(())
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResetMode {
    Soft,
    Mixed,
    Hard,
}

pub fn reset(repo: &Path, oid: &str, mode: ResetMode) -> Result<()> {
    check_arg(oid, "commit")?;
    let flag = match mode {
        ResetMode::Soft => "--soft",
        ResetMode::Mixed => "--mixed",
        ResetMode::Hard => "--hard",
    };
    run(repo, &["reset", "-q", flag, oid])?;
    Ok(())
}

/// Stops a cherry-pick, revert, merge or rebase that ended in conflicts.
pub fn abort_operation(repo: &Path) -> Result<()> {
    let git_dir = run(repo, &["rev-parse", "--absolute-git-dir"])?;
    let git_dir = Path::new(git_dir.trim());
    let cmd = if git_dir.join("rebase-merge").exists() || git_dir.join("rebase-apply").exists() {
        ["rebase", "--abort"]
    } else if git_dir.join("CHERRY_PICK_HEAD").exists() {
        ["cherry-pick", "--abort"]
    } else if git_dir.join("REVERT_HEAD").exists() {
        ["revert", "--abort"]
    } else if git_dir.join("MERGE_HEAD").exists() {
        ["merge", "--abort"]
    } else {
        return Ok(());
    };
    run(repo, &cmd)?;
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tag {
    pub name: String,
    pub oid: String,
    pub message: String,
    pub time: i64,
}

pub fn tags(repo: &Path) -> Result<Vec<Tag>> {
    let out = run(
        repo,
        &[
            "for-each-ref",
            "--sort=-creatordate",
            "--format=%(refname:short)%1f%(objectname:short)%1f%(contents:subject)%1f%(creatordate:unix)",
            "refs/tags",
        ],
    )?;
    Ok(out
        .lines()
        .filter_map(|l| {
            let mut f = l.split('\u{1f}');
            Some(Tag {
                name: f.next()?.to_string(),
                oid: f.next()?.to_string(),
                message: f.next().unwrap_or("").to_string(),
                time: f.next().and_then(|t| t.parse().ok()).unwrap_or(0),
            })
        })
        .collect())
}

pub fn tag_create(repo: &Path, name: &str, oid: &str, message: Option<&str>) -> Result<()> {
    check_arg(name, "tag name")?;
    check_arg(oid, "commit")?;
    let ok = run_raw(repo, &["check-ref-format", &format!("refs/tags/{name}")])?
        .status
        .success();
    if !ok {
        return Err(Error::Other(format!("Invalid tag name: {name}")));
    }
    match message.filter(|m| !m.trim().is_empty()) {
        Some(m) => run(repo, &["tag", "-a", name, oid, "-m", m])?,
        None => run(repo, &["tag", name, oid])?,
    };
    Ok(())
}

pub fn tag_delete(repo: &Path, name: &str) -> Result<()> {
    check_arg(name, "tag name")?;
    run(repo, &["tag", "-d", name])?;
    Ok(())
}

pub fn stash_push(repo: &Path, message: Option<&str>, untracked: bool) -> Result<()> {
    let mut args = vec!["stash", "push"];
    if untracked {
        args.push("--include-untracked");
    }
    if let Some(m) = message.filter(|m| !m.trim().is_empty()) {
        args.extend(["-m", m]);
    }
    run(repo, &args)?;
    Ok(())
}

fn check_stash(name: &str) -> Result<()> {
    let ok = name.starts_with("stash@{")
        && name.ends_with('}')
        && name[7..name.len() - 1].chars().all(|c| c.is_ascii_digit());
    if ok {
        Ok(())
    } else {
        Err(Error::Other(format!("Invalid stash: {name}")))
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StashAction {
    Apply,
    Pop,
    Drop,
}

pub fn stash_action(repo: &Path, name: &str, action: StashAction) -> Result<()> {
    check_stash(name)?;
    let verb = match action {
        StashAction::Apply => "apply",
        StashAction::Pop => "pop",
        StashAction::Drop => "drop",
    };
    run(repo, &["stash", verb, name])?;
    Ok(())
}

pub fn remote_add(repo: &Path, name: &str, url: &str) -> Result<()> {
    check_arg(name, "remote name")?;
    check_arg(url, "remote url")?;
    if url.starts_with("ext::") {
        return Err(Error::Other("This remote URL is not allowed".into()));
    }
    run(repo, &["remote", "add", name, url])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        run(p, &["init", "-b", "main"]).unwrap();
        run(p, &["config", "user.name", "T"]).unwrap();
        run(p, &["config", "user.email", "t@x"]).unwrap();
        run(p, &["config", "commit.gpgsign", "false"]).unwrap();
        run(p, &["config", "tag.gpgsign", "false"]).unwrap();
        dir
    }

    fn commit(p: &Path, file: &str, text: &str, msg: &str) {
        fs::write(p.join(file), text).unwrap();
        run(p, &["add", "."]).unwrap();
        run(p, &["commit", "-q", "-m", msg]).unwrap();
    }

    fn head_subject(p: &Path) -> String {
        run(p, &["log", "-1", "--format=%s"])
            .unwrap()
            .trim()
            .to_string()
    }

    #[test]
    fn stage_unstage_and_discard() {
        let dir = repo();
        let p = dir.path();
        commit(p, "a.txt", "one\n", "first");
        fs::write(p.join("a.txt"), "two\n").unwrap();
        fs::write(p.join("new.txt"), "n\n").unwrap();

        stage(p, &["a.txt".into()]).unwrap();
        assert!(
            run(p, &["diff", "--cached", "--name-only"])
                .unwrap()
                .contains("a.txt")
        );
        unstage(p, &["a.txt".into()]).unwrap();
        assert!(
            run(p, &["diff", "--cached", "--name-only"])
                .unwrap()
                .is_empty()
        );

        let d = worktree_diff(p, "a.txt", false, false).unwrap();
        assert!(d.text.contains("+two"));
        let d = worktree_diff(p, "new.txt", true, false).unwrap();
        assert!(d.text.contains("+n"));

        discard(
            p,
            &[
                DiscardItem {
                    path: "a.txt".into(),
                    untracked: false,
                },
                DiscardItem {
                    path: "new.txt".into(),
                    untracked: true,
                },
            ],
        )
        .unwrap();
        assert_eq!(
            fs::read_to_string(p.join("a.txt"))
                .unwrap()
                .replace('\r', ""),
            "one\n"
        );
        assert!(!p.join("new.txt").exists());
    }

    #[test]
    fn undo_revert_cherry_pick_reset() {
        let dir = repo();
        let p = dir.path();
        commit(p, "a.txt", "1\n", "first");
        commit(p, "a.txt", "2\n", "second");
        undo_last_commit(p).unwrap();
        assert_eq!(head_subject(p), "first");
        run(p, &["commit", "-q", "-m", "second again"]).unwrap();

        amend_message(p, "second, reworded").unwrap();
        assert_eq!(head_subject(p), "second, reworded");

        let oid = run(p, &["rev-parse", "HEAD"]).unwrap().trim().to_string();
        revert(p, &oid).unwrap();
        assert!(head_subject(p).starts_with("Revert"));

        run(p, &["switch", "-q", "-c", "side", "HEAD~2"]).unwrap();
        cherry_pick(p, &oid).unwrap();
        assert_eq!(head_subject(p), "second, reworded");

        reset(p, "HEAD~1", ResetMode::Hard).unwrap();
        assert_eq!(head_subject(p), "first");
        assert!(reset(p, "--hard", ResetMode::Soft).is_err());
    }

    #[test]
    fn tags_and_stashes() {
        let dir = repo();
        let p = dir.path();
        commit(p, "a.txt", "1\n", "first");
        tag_create(p, "v1.0.0", "HEAD", Some("First release")).unwrap();
        tag_create(p, "light", "HEAD", None).unwrap();
        let t = tags(p).unwrap();
        assert_eq!(t.len(), 2);
        assert!(
            t.iter()
                .any(|t| t.name == "v1.0.0" && t.message == "First release")
        );
        tag_delete(p, "light").unwrap();
        assert!(tag_create(p, "bad..tag", "HEAD", None).is_err());

        fs::write(p.join("a.txt"), "dirty\n").unwrap();
        stash_push(p, Some("wip"), true).unwrap();
        assert_eq!(super::super::stash::list(p).unwrap().len(), 1);
        stash_action(p, "stash@{0}", StashAction::Pop).unwrap();
        assert!(super::super::stash::list(p).unwrap().is_empty());
        assert!(stash_action(p, "stash@{0}; rm", StashAction::Drop).is_err());

        remote_add(p, "origin", "https://example.com/a/b.git").unwrap();
        assert!(remote_add(p, "evil", "ext::sh -c touch").is_err());
    }
}
