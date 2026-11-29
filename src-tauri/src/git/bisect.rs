//! Finding the commit that broke something, with `git bisect`: mark versions good or bad
//! (or skip them) and see which commits are still suspects.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::runner::{run, run_raw};
use crate::error::{Error, Result};

const SHOWN: usize = 300;

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Mark {
    Good,
    Bad,
    Skip,
}

impl Mark {
    fn term(self) -> &'static str {
        match self {
            Mark::Good => "good",
            Mark::Bad => "bad",
            Mark::Skip => "skip",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub oid: String,
    pub short: String,
    pub subject: String,
    pub author: String,
    pub time: i64,
    pub mark: Option<Mark>,
    /// Still possibly the commit that introduced the problem.
    pub suspect: bool,
    pub current: bool,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    pub active: bool,
    /// The range from the first known good to the first known bad commit, newest first.
    pub commits: Vec<Candidate>,
    /// Suspects not tested yet.
    pub remaining: usize,
    /// Tests still needed, roughly.
    pub steps: u32,
    /// Set when the search is over: one commit, or several if the rest were skipped.
    pub culprits: Vec<Candidate>,
    /// Both a good and a bad commit are known.
    pub ready: bool,
}

fn git_dir(repo: &Path) -> Result<PathBuf> {
    Ok(PathBuf::from(
        run(repo, &["rev-parse", "--absolute-git-dir"])?.trim(),
    ))
}

fn check_rev(repo: &Path, value: &str) -> Result<String> {
    if value.is_empty() || value.starts_with('-') {
        return Err(Error::Other(format!("Invalid revision: {value}")));
    }
    let spec = format!("{value}^{{commit}}");
    let out = run_raw(repo, &["rev-parse", "--verify", "--quiet", &spec])?;
    if !out.status.success() {
        return Err(Error::Other(format!("Unknown revision: {value}")));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Bisecting checks out old commits, which local edits could block halfway.
fn need_clean(repo: &Path) -> Result<()> {
    let out = run(repo, &["status", "--porcelain", "--untracked-files=no"])?;
    if out.trim().is_empty() {
        Ok(())
    } else {
        Err(Error::Other(
            "Commit or stash your changes before searching: bisect switches between old versions."
                .into(),
        ))
    }
}

pub fn start(repo: &Path, bad: &str, good: &str) -> Result<State> {
    let bad = check_rev(repo, bad)?;
    let good = check_rev(repo, good)?;
    need_clean(repo)?;
    if git_dir(repo)?.join("BISECT_LOG").exists() {
        return Err(Error::Other("A search is already running.".into()));
    }
    let ancestor = run_raw(repo, &["merge-base", "--is-ancestor", &good, &bad])?
        .status
        .success();
    if !ancestor || good == bad {
        return Err(Error::Other(
            "The good commit must be older than the bad one, on the same line of history.".into(),
        ));
    }
    run(repo, &["bisect", "start", &bad, &good, "--"])?;
    state(repo)
}

pub fn mark(repo: &Path, mark: Mark) -> Result<State> {
    let out = run_raw(repo, &["bisect", mark.term()])?;
    // Exit code 2: only skipped commits are left, which is a result and not a failure.
    if !out.status.success() && out.status.code() != Some(2) {
        return Err(Error::Git(
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        ));
    }
    state(repo)
}

pub fn reset(repo: &Path) -> Result<()> {
    run(repo, &["bisect", "reset"])?;
    Ok(())
}

/// The mark a test command's exit code stands for, as `git bisect run` reads it.
pub fn mark_for_exit(code: i32) -> Option<Mark> {
    match code {
        0 => Some(Mark::Good),
        125 => Some(Mark::Skip),
        1..=127 => Some(Mark::Bad),
        _ => None,
    }
}

fn refs(repo: &Path, pattern: &str) -> Result<Vec<String>> {
    Ok(
        run(repo, &["for-each-ref", "--format=%(objectname)", pattern])?
            .lines()
            .map(str::to_string)
            .collect(),
    )
}

/// The first good and bad commits the search was started with, from `git bisect log`.
fn initial_range(log: &str) -> (Option<String>, Option<String>) {
    let first = |prefix: &str| {
        log.lines()
            .find_map(|l| l.strip_prefix(prefix))
            .and_then(|l| l.strip_prefix('['))
            .and_then(|l| l.split_once(']'))
            .map(|(oid, _)| oid.to_string())
    };
    (first("# good: "), first("# bad: "))
}

pub fn state(repo: &Path) -> Result<State> {
    if !git_dir(repo)?.join("BISECT_LOG").exists() {
        return Ok(State::default());
    }
    let log = run(repo, &["bisect", "log"])?;
    let goods = refs(repo, "refs/bisect/good-*")?;
    let bad = refs(repo, "refs/bisect/bad")?.into_iter().next();
    let skipped: HashSet<String> = refs(repo, "refs/bisect/skip-*")?.into_iter().collect();
    let (Some(bad), false) = (bad, goods.is_empty()) else {
        return Ok(State {
            active: true,
            ..State::default()
        });
    };

    let mut args = vec!["rev-list", bad.as_str(), "--not"];
    args.extend(goods.iter().map(String::as_str));
    let suspects: Vec<String> = run(repo, &args)?.lines().map(str::to_string).collect();
    let suspect_set: HashSet<&str> = suspects.iter().map(String::as_str).collect();

    let (first_good, first_bad) = initial_range(&log);
    let top = first_bad.unwrap_or_else(|| bad.clone());
    let bottom = first_good.unwrap_or_else(|| goods[0].clone());
    let head = run(repo, &["rev-parse", "HEAD"])?.trim().to_string();
    let limit = format!("-n{SHOWN}");
    let describe = |revs: &[&str]| -> Result<Vec<Candidate>> {
        let mut args = vec!["log", "--format=%H%x1f%h%x1f%s%x1f%an%x1f%at"];
        args.extend_from_slice(revs);
        args.push("--");
        Ok(run(repo, &args)?
            .lines()
            .filter_map(|line| {
                let f: Vec<&str> = line.split('\u{1f}').collect();
                let oid = f.first()?.to_string();
                let mark = if oid == bad {
                    Some(Mark::Bad)
                } else if goods.contains(&oid) {
                    Some(Mark::Good)
                } else if skipped.contains(&oid) {
                    Some(Mark::Skip)
                } else {
                    None
                };
                Some(Candidate {
                    suspect: suspect_set.contains(oid.as_str()),
                    current: oid == head,
                    mark,
                    short: f.get(1)?.to_string(),
                    subject: f.get(2)?.to_string(),
                    author: f.get(3)?.to_string(),
                    time: f.get(4)?.parse().unwrap_or(0),
                    oid,
                })
            })
            .collect())
    };

    let exclude = format!("^{bottom}");
    let mut commits = describe(&[&limit, &top, &exclude])?;
    // The known good end of the range closes the picture.
    commits.extend(describe(&["-n1", &bottom])?);

    let untested = suspects
        .iter()
        .filter(|s| **s != bad && !skipped.contains(*s))
        .count();
    let culprits = if untested == 0 {
        let mut ids = vec![bad.as_str()];
        ids.extend(suspects.iter().map(String::as_str).filter(|s| *s != bad));
        let mut args = vec!["--no-walk=unsorted"];
        args.extend(ids.iter().take(20));
        describe(&args)?
    } else {
        Vec::new()
    };

    Ok(State {
        active: true,
        ready: true,
        remaining: untested,
        steps: usize::BITS - untested.leading_zeros(),
        commits,
        culprits,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// Ten commits; the file says "broken" from the seventh on.
    fn repo() -> (tempfile::TempDir, Vec<String>) {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        run(p, &["init", "-q", "-b", "main"]).unwrap();
        run(p, &["config", "user.name", "T"]).unwrap();
        run(p, &["config", "user.email", "t@x"]).unwrap();
        run(p, &["config", "commit.gpgsign", "false"]).unwrap();
        let mut ids = Vec::new();
        for i in 1..=10 {
            let state = if i >= 7 { "broken" } else { "fine" };
            fs::write(p.join("f"), format!("{state} {i}\n")).unwrap();
            run(p, &["add", "."]).unwrap();
            run(p, &["commit", "-q", "-m", &format!("c{i}")]).unwrap();
            ids.push(run(p, &["rev-parse", "HEAD"]).unwrap().trim().to_string());
        }
        (dir, ids)
    }

    #[test]
    fn finds_the_commit_that_broke_it() {
        let (d, ids) = repo();
        let p = d.path();
        let mut state = start(p, "HEAD", &ids[0]).unwrap();
        assert!(state.active && state.ready);
        assert_eq!(state.commits.len(), 10);
        assert_eq!(state.remaining, 8);
        let mut tries = 0;
        while state.culprits.is_empty() {
            let broken = fs::read_to_string(p.join("f"))
                .unwrap()
                .starts_with("broken");
            state = mark(p, if broken { Mark::Bad } else { Mark::Good }).unwrap();
            tries += 1;
            assert!(tries < 6);
        }
        assert_eq!(state.culprits.len(), 1);
        assert_eq!(state.culprits[0].subject, "c7");
        assert!(state.commits.iter().any(|c| !c.suspect));
        reset(p).unwrap();
        assert!(!super::state(p).unwrap().active);
    }

    #[test]
    fn refuses_a_backwards_range_and_dirty_trees() {
        let (d, ids) = repo();
        let p = d.path();
        assert!(start(p, &ids[0], "HEAD").is_err());
        assert!(start(p, "HEAD", "--help").is_err());
        fs::write(p.join("f"), "edited").unwrap();
        assert!(start(p, "HEAD", &ids[0]).is_err());
    }

    #[test]
    fn reads_exit_codes_like_git_does() {
        assert_eq!(mark_for_exit(0), Some(Mark::Good));
        assert_eq!(mark_for_exit(1), Some(Mark::Bad));
        assert_eq!(mark_for_exit(125), Some(Mark::Skip));
        assert_eq!(mark_for_exit(128), None);
        assert_eq!(mark_for_exit(-1), None);
    }
}
