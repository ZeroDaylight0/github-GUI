//! Times what Grafit does when it opens and browses a repository, using the app's own
//! backend code, on a repository already on disk. The Large repositories workflow runs it
//! on clones of the Linux kernel, Chromium and nixpkgs.
//!
//!   cargo run --release --example repo_bench -- <repo> [label] > result.json
//!
//! Each step runs three times and the median is reported, first with the repository as
//! cloned, then again after Grafit's "Large repository" settings are applied.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use grafit_lib::testing::{branches, files, history, scale, status};
use serde_json::{Value, json};

const RUNS: usize = 3;

fn round(ms: f64) -> f64 {
    (ms * 10.0).round() / 10.0
}

/// First run (what opening the repository costs) and the median of the next three.
fn timed<T>(mut f: impl FnMut() -> T) -> (Value, T) {
    let t = Instant::now();
    let mut last = f();
    let first = t.elapsed().as_secs_f64() * 1000.0;
    let mut times = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        let t = Instant::now();
        last = f();
        times.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (
        json!({ "first": round(first), "median": round(times[RUNS / 2]) }),
        last,
    )
}

/// Peak resident memory of this process so far, in MB (Linux and macOS report it in
/// different units; only Linux runs the workflow).
fn peak_rss_mb() -> Option<f64> {
    let s = std::fs::read_to_string("/proc/self/status").ok()?;
    let kb: f64 = s
        .lines()
        .find(|l| l.starts_with("VmHWM:"))?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()?;
    Some((kb / 1024.0).round())
}

fn git(repo: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(repo)
        .args(args)
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// Plain `git` for the same work, so the table shows Grafit's own overhead.
fn git_ms(repo: &Path, args: &[&str]) -> Value {
    timed(|| {
        Command::new("git")
            .current_dir(repo)
            .args(args)
            .output()
            .unwrap()
    })
    .0
}

fn steps(repo: &Path, commits: u64) -> Value {
    let (status_ms, st) = timed(|| status::status(repo).unwrap());
    let (files_ms, list) = timed(|| files::list(repo, None).unwrap());
    let stamp = list.stamp.clone();
    let tracked = list.files.as_ref().map_or(0, Vec::len);
    let (files_cached_ms, again) = timed(|| files::list(repo, Some(&stamp)).unwrap());
    assert!(
        again.files.is_none(),
        "unchanged index must not resend the list"
    );
    let (log_ms, first) = timed(|| history::log(repo, 1000, 0).unwrap());
    let deep = (commits / 2).min(u32::MAX as u64) as u32;
    let (log_deep_ms, _) = timed(|| history::log(repo, 1000, deep).unwrap());
    let (branches_ms, _) = timed(|| branches::list(repo).unwrap());
    let head = first.first().map(|c| c.oid.clone()).unwrap_or_default();
    let (commit_files_ms, changed) =
        timed(|| history::commit_files(repo, &head).unwrap_or_default());
    let (commit_diff_ms, _) = match changed.first() {
        Some(f) => timed(|| history::commit_diff(repo, &head, &f.path, false).ok()),
        None => (Value::Null, None),
    };
    json!({
        "statusMs": status_ms,
        "changedFiles": st.files.len(),
        "fileListMs": files_ms,
        "trackedFiles": tracked,
        "fileListCachedMs": files_cached_ms,
        "historyFirstPageMs": log_ms,
        "historyDeepPageMs": log_deep_ms,
        "historyDeepSkip": deep,
        "branchesMs": branches_ms,
        "commitFilesMs": commit_files_ms,
        "commitDiffMs": commit_diff_ms,
        "gitStatusMs": git_ms(repo, &["status", "--porcelain=v2", "--branch", "-z"]),
        "gitLsFilesMs": git_ms(repo, &["ls-files", "-z"]),
    })
}

fn main() {
    let mut args = std::env::args().skip(1);
    let repo = PathBuf::from(args.next().expect("usage: repo_bench <repo> [label]"));
    let label = args
        .next()
        .unwrap_or_else(|| repo.file_name().unwrap().to_string_lossy().into());
    let commits: u64 = git(&repo, &["rev-list", "--count", "--all"])
        .parse()
        .unwrap_or(0);

    let info = scale::info(&repo).unwrap();
    let before = steps(&repo, commits);

    let t = Instant::now();
    scale::apply(
        &repo,
        &scale::ScaleSettings {
            fsmonitor: cfg!(any(windows, target_os = "macos")),
            untracked_cache: true,
            many_files: true,
            commit_graph: true,
            maintenance: false,
        },
    )
    .unwrap();
    let apply_ms = (t.elapsed().as_secs_f64() * 1000.0).round();
    let after = steps(&repo, commits);

    let result = json!({
        "label": label,
        "commits": commits,
        "partial": info.partial,
        "shallow": info.shallow,
        "git": git(&repo, &["version"]),
        "before": before,
        "applySettingsMs": apply_ms,
        "after": after,
        "peakRssMb": peak_rss_mb(),
    });
    println!("{}", serde_json::to_string_pretty(&result).unwrap());
}
