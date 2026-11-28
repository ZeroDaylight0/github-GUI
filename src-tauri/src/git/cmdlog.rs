//! Records every git command Grafit runs, so the UI can show exactly what happened.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: u64,
    /// Unix milliseconds.
    pub at: u128,
    pub dir: String,
    pub command: String,
    pub millis: u128,
    pub ok: bool,
    /// First lines of stderr when the command failed.
    pub error: Option<String>,
}

const KEEP: usize = 300;

type Sink = Box<dyn Fn(&Entry) + Send + Sync>;

static LOG: Mutex<VecDeque<Entry>> = Mutex::new(VecDeque::new());
static NEXT: Mutex<u64> = Mutex::new(1);
static SINK: OnceLock<Sink> = OnceLock::new();

/// Installs a callback that receives each entry as it happens (used to emit UI events).
pub fn set_sink(sink: Sink) {
    let _ = SINK.set(sink);
}

fn quote(arg: &str) -> String {
    if arg.is_empty() || arg.chars().any(|c| c.is_whitespace() || c == '"') {
        format!("\"{}\"", arg.replace('"', "\\\""))
    } else {
        arg.to_string()
    }
}

pub fn record(dir: &Path, args: &[&str], took: Duration, ok: bool, stderr: &[u8]) {
    let id = {
        let mut n = NEXT.lock().unwrap_or_else(|e| e.into_inner());
        let id = *n;
        *n += 1;
        id
    };
    let error = (!ok).then(|| {
        String::from_utf8_lossy(stderr)
            .lines()
            .take(4)
            .collect::<Vec<_>>()
            .join("\n")
    });
    let entry = Entry {
        id,
        at: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0),
        dir: dir.display().to_string(),
        command: std::iter::once("git".to_string())
            .chain(args.iter().map(|a| quote(a)))
            .collect::<Vec<_>>()
            .join(" "),
        millis: took.as_millis(),
        ok,
        error,
    };
    if let Some(sink) = SINK.get() {
        sink(&entry);
    }
    let mut log = LOG.lock().unwrap_or_else(|e| e.into_inner());
    if log.len() == KEEP {
        log.pop_front();
    }
    log.push_back(entry);
}

pub fn entries() -> Vec<Entry> {
    LOG.lock()
        .map(|l| l.iter().cloned().collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_arguments_with_spaces() {
        assert_eq!(quote("a b"), "\"a b\"");
        assert_eq!(quote("plain"), "plain");
        assert_eq!(quote(""), "\"\"");
    }
}
