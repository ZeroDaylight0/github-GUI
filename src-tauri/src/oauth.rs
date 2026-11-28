//! "Sign in with GitHub" in the system browser, the way VS Code and GitHub Desktop do it.
//!
//! Grafit opens github.com in the default browser, where the user signs in however they
//! like (password, passkey, Google, SSO) and approves access. GitHub then redirects to a
//! short-lived server on 127.0.0.1, Grafit exchanges the one-time code for a token
//! (OAuth authorization code flow with PKCE) and keeps the token in the OS keychain.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use base64::Engine;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager, State};

use crate::accounts::{self, Account, Accounts, Provider};
use crate::error::{Error, Result};

const TIMEOUT: Duration = Duration::from_secs(300);
const SCOPES: &str = "repo read:org workflow write:public_key";

static CANCEL: AtomicBool = AtomicBool::new(false);

/// OAuth app of the Grafit project, built in by the release workflow.
fn credentials() -> Option<(&'static str, &'static str)> {
    let id = option_env!("GRAFIT_GITHUB_CLIENT_ID").filter(|s| !s.is_empty())?;
    let secret = option_env!("GRAFIT_GITHUB_CLIENT_SECRET").filter(|s| !s.is_empty())?;
    Some((id, secret))
}

#[tauri::command]
pub fn github_web_available() -> bool {
    credentials().is_some()
}

#[tauri::command]
pub fn github_web_cancel() {
    CANCEL.store(true, Ordering::SeqCst);
}

fn random_hex(bytes: usize) -> String {
    let mut out = String::new();
    while out.len() < bytes * 2 {
        out.push_str(&uuid::Uuid::new_v4().simple().to_string());
    }
    out.truncate(bytes * 2);
    out
}

pub fn pkce_challenge(verifier: &str) -> String {
    let hash = Sha256::digest(verifier.as_bytes());
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(hash)
}

/// Reads `code`, `state` and `error` from a request line like `GET /callback?code=..&state=.. HTTP/1.1`.
pub fn parse_callback(request_line: &str) -> Option<Vec<(String, String)>> {
    let target = request_line.split_whitespace().nth(1)?;
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    if path != "/callback" {
        return None;
    }
    let url = reqwest::Url::parse(&format!("http://127.0.0.1/?{query}")).ok()?;
    Some(
        url.query_pairs()
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect(),
    )
}

fn page(ok: bool, text: &str) -> String {
    let (title, color) = if ok {
        ("Signed in to Grafit", "#7c3aed")
    } else {
        ("Sign-in did not finish", "#dc2626")
    };
    let body = format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{title}</title>
<style>body{{margin:0;min-height:100vh;display:grid;place-items:center;background:#0e0b14;color:#f2eef8;font:15px/1.5 system-ui,-apple-system,"Segoe UI",sans-serif}}
.card{{max-width:420px;padding:36px 40px;border-radius:18px;background:#17121f;border:1px solid #2b2239;text-align:center}}
.dot{{width:52px;height:52px;margin:0 auto 18px;border-radius:50%;background:{color};display:grid;place-items:center;font-size:26px;color:#fff}}
h1{{margin:0 0 8px;font-size:20px}}p{{margin:0;color:#b9b0c9}}</style></head>
<body><div class="card"><div class="dot">{mark}</div><h1>{title}</h1><p>{text}</p></div></body></html>"#,
        mark = if ok { "&#10003;" } else { "!" },
    );
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn respond(mut stream: TcpStream, ok: bool, text: &str) {
    let _ = stream.write_all(page(ok, text).as_bytes());
    let _ = stream.flush();
}

/// Waits for GitHub's redirect and returns the authorization code.
fn wait_for_code(listener: TcpListener, state: &str) -> Result<String> {
    listener.set_nonblocking(true)?;
    let deadline = Instant::now() + TIMEOUT;
    loop {
        if CANCEL.load(Ordering::SeqCst) {
            return Err(Error::Other("Sign-in was cancelled.".into()));
        }
        if Instant::now() > deadline {
            return Err(Error::Other("Sign-in timed out. Try again.".into()));
        }
        match listener.accept() {
            Ok((mut stream, _)) => {
                stream.set_nonblocking(false)?;
                stream.set_read_timeout(Some(Duration::from_secs(5)))?;
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let line = req.lines().next().unwrap_or("");
                let Some(params) = parse_callback(line) else {
                    // Browsers also ask for /favicon.ico; answer and keep waiting.
                    let _ = stream.write_all(
                        b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                    );
                    continue;
                };
                let get = |k: &str| {
                    params
                        .iter()
                        .find(|(key, _)| key == k)
                        .map(|(_, v)| v.clone())
                };
                if let Some(err) = get("error") {
                    let desc = get("error_description").unwrap_or(err);
                    respond(
                        stream,
                        false,
                        "You can close this tab and try again in Grafit.",
                    );
                    return Err(Error::Other(desc));
                }
                if get("state").as_deref() != Some(state) {
                    respond(
                        stream,
                        false,
                        "The response did not match this sign-in. Start again in Grafit.",
                    );
                    return Err(Error::Other(
                        "Sign-in response did not match. Start again.".into(),
                    ));
                }
                let code = get("code")
                    .ok_or_else(|| Error::Other("GitHub did not return a code".into()))?;
                respond(stream, true, "You can close this tab and return to Grafit.");
                return Ok(code);
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(120))
            }
            Err(e) => return Err(e.into()),
        }
    }
}

#[tauri::command]
pub async fn github_web_signin(app: AppHandle, state: State<'_, Accounts>) -> Result<Account> {
    let (client_id, secret) = credentials().ok_or_else(|| {
        Error::Other(
            "Browser sign-in is not set up in this build. Sign in with a token instead.".into(),
        )
    })?;
    CANCEL.store(false, Ordering::SeqCst);

    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let redirect = format!("http://127.0.0.1:{port}/callback");
    let verifier = random_hex(32);
    let csrf = random_hex(16);

    let mut url =
        reqwest::Url::parse("https://github.com/login/oauth/authorize").expect("static url");
    url.query_pairs_mut()
        .append_pair("client_id", client_id)
        .append_pair("redirect_uri", &redirect)
        .append_pair("scope", SCOPES)
        .append_pair("state", &csrf)
        .append_pair("code_challenge", &pkce_challenge(&verifier))
        .append_pair("code_challenge_method", "S256")
        .append_pair("allow_signup", "true");
    tauri_plugin_opener::open_url(url.as_str(), None::<&str>)
        .map_err(|e| Error::Other(e.to_string()))?;

    let code = {
        let csrf = csrf.clone();
        tauri::async_runtime::spawn_blocking(move || wait_for_code(listener, &csrf))
            .await
            .map_err(|e| Error::Other(e.to_string()))??
    };

    let client = reqwest::Client::builder()
        .user_agent("Grafit")
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| Error::Other(e.to_string()))?;
    let v: serde_json::Value = client
        .post("https://github.com/login/oauth/access_token")
        .header("Accept", "application/json")
        .form(&[
            ("client_id", client_id),
            ("client_secret", secret),
            ("code", code.as_str()),
            ("redirect_uri", redirect.as_str()),
            ("code_verifier", verifier.as_str()),
        ])
        .send()
        .await
        .map_err(|e| Error::Other(format!("Could not reach github.com: {e}")))?
        .json()
        .await
        .map_err(|e| Error::Other(e.to_string()))?;
    if let Some(err) = v["error"].as_str() {
        return Err(Error::Other(
            v["error_description"].as_str().unwrap_or(err).to_string(),
        ));
    }
    let token = v["access_token"]
        .as_str()
        .ok_or_else(|| Error::Other("GitHub did not return a token".into()))?;

    let account =
        accounts::save_token_account(&app, &state, Provider::Github, "github.com", token).await?;
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
    Ok(account)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_challenge_is_base64url_sha256() {
        // Checked against Python: base64.urlsafe_b64encode(sha256(v)).rstrip("=").
        assert_eq!(
            pkce_challenge("dBjftJeZ4CVP-mA4-1qMtDXpxfH7f0_2-k-LmnK7zj"),
            "28BwddowUdVgX8xXsHUywqbjAFKh859wCsOIEQhU2-U"
        );
    }

    #[test]
    fn parses_redirect() {
        let p = parse_callback("GET /callback?code=abc&state=xyz HTTP/1.1").unwrap();
        assert!(p.contains(&("code".into(), "abc".into())));
        assert!(p.contains(&("state".into(), "xyz".into())));
        assert!(parse_callback("GET /favicon.ico HTTP/1.1").is_none());
        let e = parse_callback(
            "GET /callback?error=access_denied&error_description=The+user+denied HTTP/1.1",
        )
        .unwrap();
        assert!(e.contains(&("error_description".into(), "The user denied".into())));
    }

    #[test]
    fn random_hex_has_requested_length() {
        assert_eq!(random_hex(32).len(), 64);
        assert_ne!(random_hex(16), random_hex(16));
    }
}
