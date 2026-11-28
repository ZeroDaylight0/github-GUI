use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

use serde::Serialize;

use crate::error::{Error, Result};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitBinary {
    pub path: PathBuf,
    pub version: String,
    /// "system" for a git found on PATH, "bundled" for the copy Grafit manages.
    pub source: &'static str,
}

static GIT: OnceLock<GitBinary> = OnceLock::new();

fn probe(path: &Path, source: &'static str) -> Option<GitBinary> {
    let out = base_command(path).arg("--version").output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let version = text.trim().trim_start_matches("git version ").to_string();
    Some(GitBinary {
        path: path.to_path_buf(),
        version,
        source,
    })
}

fn bundled_candidate() -> Option<PathBuf> {
    let base = dirs::data_local_dir()?.join("Grafit").join("git");
    let exe = if cfg!(windows) {
        base.join("cmd").join("git.exe")
    } else {
        base.join("bin").join("git")
    };
    exe.exists().then_some(exe)
}

fn locate() -> Option<GitBinary> {
    if let Some(custom) = std::env::var_os("GRAFIT_GIT")
        && let Some(found) = probe(Path::new(&custom), "system")
    {
        return Some(found);
    }
    if let Ok(path) = which::which("git")
        && let Some(found) = probe(&path, "system")
    {
        return Some(found);
    }
    // Git installed while Grafit runs is not on this process's PATH yet: try the usual folders.
    for dir in installed_candidates() {
        if let Some(found) = probe(&dir, "system") {
            return Some(found);
        }
    }
    bundled_candidate().and_then(|p| probe(&p, "bundled"))
}

fn installed_candidates() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if cfg!(windows) {
        for var in ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)"] {
            if let Some(base) = std::env::var_os(var) {
                v.push(PathBuf::from(base).join("Git").join("cmd").join("git.exe"));
            }
        }
        if let Some(local) = dirs::data_local_dir() {
            v.push(
                local
                    .join("Programs")
                    .join("Git")
                    .join("cmd")
                    .join("git.exe"),
            );
        }
    } else {
        for p in [
            "/usr/bin/git",
            "/usr/local/bin/git",
            "/opt/homebrew/bin/git",
        ] {
            v.push(PathBuf::from(p));
        }
    }
    v.retain(|p| p.exists());
    v
}

/// The git Grafit uses. Once found it is kept; while it is missing every call looks again,
/// so installing Git while Grafit is open works without a restart.
pub fn git_binary() -> Option<&'static GitBinary> {
    if let Some(g) = GIT.get() {
        return Some(g);
    }
    let found = locate()?;
    Some(GIT.get_or_init(|| found))
}

fn base_command(git: &Path) -> Command {
    let mut cmd = Command::new(git);
    // Never block on an interactive credential prompt in a GUI process.
    cmd.env("GIT_TERMINAL_PROMPT", "0");
    // Status refreshes must not take index.lock, or a git command the user runs in a
    // terminal at the same moment fails with "index.lock exists".
    cmd.env("GIT_OPTIONAL_LOCKS", "0");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Runs git in `dir` and returns its output whether or not it succeeded.
pub fn run_raw(dir: &Path, args: &[&str]) -> Result<Output> {
    run_raw_env(dir, args, &[])
}

/// Like [`run_raw`] with extra environment variables. Secrets (tokens) are passed this way,
/// never as arguments, so they stay out of the process list and the command log.
pub fn run_raw_env(dir: &Path, args: &[&str], envs: &[(String, String)]) -> Result<Output> {
    let git = git_binary().ok_or(Error::GitNotFound)?;
    let started = std::time::Instant::now();
    let output = base_command(&git.path)
        .current_dir(dir)
        .envs(envs.iter().map(|(k, v)| (k.as_str(), v.as_str())))
        .args(["-c", "core.quotepath=false", "-c", "color.ui=false"])
        .args(args)
        .output()?;
    super::cmdlog::record(
        dir,
        args,
        started.elapsed(),
        output.status.success(),
        &output.stderr,
    );
    Ok(output)
}

/// Runs git with `input` piped to stdin; used for long path lists
/// (`--pathspec-from-file=-`) that would overflow the command line on Windows.
pub fn run_with_stdin(dir: &Path, args: &[&str], input: &[u8]) -> Result<String> {
    use std::io::Write;
    use std::process::Stdio;

    let git = git_binary().ok_or(Error::GitNotFound)?;
    let started = std::time::Instant::now();
    let mut child = base_command(&git.path)
        .current_dir(dir)
        .args(["-c", "core.quotepath=false", "-c", "color.ui=false"])
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .expect("stdin is piped")
        .write_all(input)?;
    let output = child.wait_with_output()?;
    super::cmdlog::record(
        dir,
        args,
        started.elapsed(),
        output.status.success(),
        &output.stderr,
    );
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(Error::Git(
            String::from_utf8_lossy(&output.stderr).trim().to_string(),
        ))
    }
}

/// Runs git in `dir` and returns stdout, turning a non-zero exit into an error.
pub fn run(dir: &Path, args: &[&str]) -> Result<String> {
    run_env(dir, args, &[])
}

/// Like [`run`] with extra environment variables.
pub fn run_env(dir: &Path, args: &[&str], envs: &[(String, String)]) -> Result<String> {
    let output = run_raw_env(dir, args, envs)?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(Error::Git(stderr.trim().to_string()))
    }
}
