//! HTTP helpers shared by every provider: client, error messages, JSON field access.

use serde_json::Value;

use crate::error::{Error, Result};

pub fn client() -> Result<reqwest::Client> {
    crate::net::client(25)
}

pub fn unreachable(host: &str, e: reqwest::Error) -> Error {
    Error::Other(format!("Could not reach {host}: {e}"))
}

/// Turns an HTTP answer into JSON, or into an error that says what to do.
pub async fn check(resp: reqwest::Response, host: &str) -> Result<Value> {
    let status = resp.status();
    if status == reqwest::StatusCode::NO_CONTENT {
        return Ok(Value::Null);
    }
    if status.is_success() {
        let text = resp.text().await.map_err(|e| Error::Other(e.to_string()))?;
        if text.trim().is_empty() {
            return Ok(Value::Null);
        }
        return serde_json::from_str(&text).map_err(|e| Error::Other(e.to_string()));
    }
    let body: Value = resp.json().await.unwrap_or(Value::Null);
    let msg = message(&body);
    let hint = match status.as_u16() {
        401 => "The token was rejected. Sign in again in Settings → Accounts.".to_string(),
        403 if msg.to_ascii_lowercase().contains("rate limit") => {
            "The API rate limit was reached. Add an account to get a much higher limit.".to_string()
        }
        403 => format!("Access denied by {host}. The token may lack the needed scope. {msg}"),
        404 => {
            format!("Not found on {host}. For a private repository, add an account with access.")
        }
        409 | 422 => format!(
            "{host} rejected the request: {}",
            validation(&body).unwrap_or(msg)
        ),
        _ => format!("{host} answered {status}. {msg}"),
    };
    Err(Error::Other(hint.trim().to_string()))
}

/// Plain-text answer (CI logs), with the same error handling as [`check`].
pub async fn check_text(resp: reqwest::Response, host: &str) -> Result<String> {
    if resp.status().is_success() {
        return resp.text().await.map_err(|e| Error::Other(e.to_string()));
    }
    check(resp, host).await.map(|_| String::new())
}

/// The error message in any provider's error body.
fn message(body: &Value) -> String {
    body["message"]
        .as_str()
        .or(body["error"].as_str())
        .or(body["errors"][0]["message"].as_str())
        .unwrap_or("")
        .to_string()
}

fn validation(body: &Value) -> Option<String> {
    let errs = body["errors"].as_array()?;
    let parts: Vec<String> = errs
        .iter()
        .filter_map(|e| {
            e["message"]
                .as_str()
                .map(str::to_string)
                .or_else(|| e["code"].as_str().map(str::to_string))
        })
        .collect();
    (!parts.is_empty()).then(|| parts.join("; "))
}

/// String field or "".
pub fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

pub fn arr(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or(&[])
}

/// Millisecond Unix time (Bitbucket) as an RFC 3339 string the UI understands.
pub fn millis_to_rfc3339(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    // Civil-from-days (Howard Hinnant), valid for the whole proleptic Gregorian range.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

/// Splits a unified diff of many files into (path, patch body) pairs.
pub fn split_diff(diff: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for line in diff.lines() {
        if let Some(rest) = line.strip_prefix("diff --git ") {
            let path = rest
                .rsplit_once(" b/")
                .map(|(_, b)| b.to_string())
                .unwrap_or_else(|| rest.to_string());
            out.push((path, String::new()));
            continue;
        }
        let Some((_, body)) = out.last_mut() else {
            continue;
        };
        if body.is_empty()
            && (line.starts_with("index ")
                || line.starts_with("--- ")
                || line.starts_with("+++ ")
                || line.starts_with("new file")
                || line.starts_with("deleted file")
                || line.starts_with("similarity")
                || line.starts_with("rename "))
        {
            continue;
        }
        body.push_str(line);
        body.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_millis() {
        assert_eq!(millis_to_rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(millis_to_rfc3339(1_764_288_000_000), "2025-11-28T00:00:00Z");
    }

    #[test]
    fn splits_multi_file_diffs() {
        let d = "diff --git a/x.rs b/x.rs\nindex 1..2 100644\n--- a/x.rs\n+++ b/x.rs\n@@ -1 +1 @@\n-a\n+b\ndiff --git a/y b/y\nnew file mode 100644\n--- /dev/null\n+++ b/y\n@@ -0,0 +1 @@\n+n\n";
        let parts = split_diff(d);
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0], ("x.rs".into(), "@@ -1 +1 @@\n-a\n+b\n".into()));
        assert_eq!(parts[1].0, "y");
    }
}
