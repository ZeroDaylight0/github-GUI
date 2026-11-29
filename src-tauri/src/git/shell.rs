//! Commands the user types themselves (a test command for bisect or a task workspace):
//! run through the system shell, with their output kept and a way to stop them.

use std::collections::HashMap;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{LazyLock, Mutex};

use serde::Serialize;

use crate::error::{Error, Result};

const KEEP: usize = 64 * 1024;

/// Process ids of running commands, by the id the interface chose.
static RUNNING: LazyLock<Mutex<HashMap<String, u32>>> = LazyLock::new(Default::default);

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShellResult {
    pub code: i32,
    /// The last 64 KB of stdout and stderr together.
    pub output: String,
}

fn shell(command: &str) -> Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut cmd = Command::new("cmd");
        // The line goes to cmd exactly as typed; Rust's own quoting would break it.
        cmd.raw_arg("/D /S /C")
            .raw_arg(format!("\"{command}\""))
            .creation_flags(CREATE_NO_WINDOW);
        cmd
    }
    #[cfg(not(windows))]
    {
        use std::os::unix::process::CommandExt;
        let mut cmd = Command::new("sh");
        // A group of its own, so stopping it also stops what it started.
        cmd.arg("-c").arg(command).process_group(0);
        cmd
    }
}

fn drain(
    mut pipe: impl Read + Send + 'static,
    into: std::sync::Arc<Mutex<Vec<u8>>>,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut buf = [0u8; 8192];
        while let Ok(n) = pipe.read(&mut buf) {
            if n == 0 {
                break;
            }
            if let Ok(mut kept) = into.lock() {
                kept.extend_from_slice(&buf[..n]);
                if kept.len() > KEEP {
                    let extra = kept.len() - KEEP;
                    kept.drain(..extra);
                }
            }
        }
    })
}

/// Runs `command` in `dir` and waits for it to end.
pub fn run(dir: &Path, command: &str, id: &str) -> Result<ShellResult> {
    if command.trim().is_empty() || command.contains(['\n', '\0']) {
        return Err(Error::Other("Enter a single command".into()));
    }
    let mut child = shell(command)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Ok(mut running) = RUNNING.lock() {
        running.insert(id.to_string(), child.id());
    }
    let kept = std::sync::Arc::new(Mutex::new(Vec::new()));
    let out = child.stdout.take().map(|p| drain(p, kept.clone()));
    let err = child.stderr.take().map(|p| drain(p, kept.clone()));
    let status = child.wait();
    if let Ok(mut running) = RUNNING.lock() {
        running.remove(id);
    }
    for thread in [out, err].into_iter().flatten() {
        let _ = thread.join();
    }
    let output = kept
        .lock()
        .map(|k| String::from_utf8_lossy(&k).into_owned())
        .unwrap_or_default();
    Ok(ShellResult {
        code: status?.code().unwrap_or(-1),
        output,
    })
}

/// Stops the command started under `id`, with everything it started.
pub fn cancel(id: &str) {
    let Some(pid) = RUNNING.lock().ok().and_then(|r| r.get(id).copied()) else {
        return;
    };
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = Command::new("taskkill")
            .args(["/T", "/F", "/PID", &pid.to_string()])
            .creation_flags(0x0800_0000)
            .output();
    }
    #[cfg(not(windows))]
    {
        let _ = Command::new("kill")
            .args(["-TERM", "--", &format!("-{pid}")])
            .output();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_exit_code_and_output() {
        let d = tempfile::tempdir().unwrap();
        let r = run(d.path(), "echo hello && exit 3", "t1").unwrap();
        assert_eq!(r.code, 3);
        assert!(r.output.contains("hello"), "{}", r.output);
        assert!(run(d.path(), "  ", "t2").is_err());
    }
}
