//! Hosting accounts (GitHub, GitHub Enterprise, GitLab, Gitea/Forgejo).
//!
//! Only non-secret metadata is written to disk. Tokens live in the OS credential
//! store: Windows Credential Manager, macOS Keychain or the Secret Service on Linux.

use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};

use crate::error::{Error, Result};

const KEYRING_SERVICE: &str = "Grafit";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Github,
    Gitlab,
    Gitea,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub id: String,
    pub provider: Provider,
    /// Web host, e.g. `github.com` or `gitlab.company.com`.
    pub host: String,
    pub login: String,
    pub name: Option<String>,
    pub is_default: bool,
}

#[derive(Default)]
pub struct Accounts(pub Mutex<Vec<Account>>);

fn store_path(app: &AppHandle) -> Result<PathBuf> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| Error::Other(e.to_string()))?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("accounts.json"))
}

fn save(app: &AppHandle, list: &[Account]) -> Result<()> {
    let json = serde_json::to_string_pretty(list).map_err(|e| Error::Other(e.to_string()))?;
    std::fs::write(store_path(app)?, json)?;
    Ok(())
}

pub fn init(app: &AppHandle) {
    let list: Vec<Account> = store_path(app)
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    app.manage(Accounts(Mutex::new(list)));
}

/// Normalizes "https://github.com/" or "github.com" to "github.com".
pub fn normalize_host(host: &str) -> String {
    host.trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_end_matches('/')
        .to_ascii_lowercase()
}

/// REST endpoint that returns the signed-in user for each provider.
pub fn user_endpoint(provider: Provider, host: &str) -> String {
    match provider {
        Provider::Github if host == "github.com" => "https://api.github.com/user".into(),
        Provider::Github => format!("https://{host}/api/v3/user"),
        Provider::Gitlab => format!("https://{host}/api/v4/user"),
        Provider::Gitea => format!("https://{host}/api/v1/user"),
    }
}

#[derive(Deserialize)]
struct RemoteUser {
    login: Option<String>,
    username: Option<String>,
    name: Option<String>,
    full_name: Option<String>,
}

async fn verify(provider: Provider, host: &str, token: &str) -> Result<(String, Option<String>)> {
    let client = reqwest::Client::builder()
        .user_agent("Grafit")
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| Error::Other(e.to_string()))?;
    let mut req = client.get(user_endpoint(provider, host));
    req = match provider {
        Provider::Github => req
            .bearer_auth(token)
            .header("Accept", "application/vnd.github+json"),
        Provider::Gitlab => req.header("PRIVATE-TOKEN", token),
        Provider::Gitea => req.header("Authorization", format!("token {token}")),
    };
    let resp = req
        .send()
        .await
        .map_err(|e| Error::Other(format!("Could not reach {host}: {e}")))?;
    let status = resp.status();
    if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
        return Err(Error::Other(
            "The token was rejected. Check that it is correct and not expired.".into(),
        ));
    }
    if !status.is_success() {
        return Err(Error::Other(format!("{host} answered {status}")));
    }
    let user: RemoteUser = resp.json().await.map_err(|e| Error::Other(e.to_string()))?;
    let login = user
        .login
        .or(user.username)
        .ok_or_else(|| Error::Other("The server did not return a user name".into()))?;
    let name = user.name.or(user.full_name).filter(|n| !n.is_empty());
    Ok((login, name))
}

fn entry(id: &str) -> Result<keyring::Entry> {
    keyring::Entry::new(KEYRING_SERVICE, id).map_err(|e| Error::Other(e.to_string()))
}

/// Token for an account, read from the OS credential store.
pub fn token(id: &str) -> Result<String> {
    entry(id)?
        .get_password()
        .map_err(|e| Error::Other(e.to_string()))
}

#[tauri::command]
pub fn accounts_list(state: State<'_, Accounts>) -> Vec<Account> {
    state.0.lock().map(|l| l.clone()).unwrap_or_default()
}

#[tauri::command]
pub async fn account_add(
    app: AppHandle,
    state: State<'_, Accounts>,
    provider: Provider,
    host: String,
    token: String,
) -> Result<Account> {
    store_account(&app, &state, provider, &host, &token).await
}

/// Used by other sign-in flows (browser OAuth) to save the token they received.
pub async fn save_token_account(
    app: &AppHandle,
    state: &Accounts,
    provider: Provider,
    host: &str,
    token: &str,
) -> Result<Account> {
    store_account(app, state, provider, host, token).await
}

/// Verifies a token against the server and saves the account (token to the OS keychain).
async fn store_account(
    app: &AppHandle,
    state: &Accounts,
    provider: Provider,
    host: &str,
    token: &str,
) -> Result<Account> {
    let host = normalize_host(host);
    if host.is_empty() || host.contains(['/', ' ', '\\']) {
        return Err(Error::Other(format!("Invalid server address: {host}")));
    }
    let token = token.trim().to_string();
    if token.is_empty() {
        return Err(Error::Other("Token is empty".into()));
    }
    let (login, name) = verify(provider, &host, &token).await?;

    let mut list = state.0.lock().map_err(|e| Error::Other(e.to_string()))?;
    // Signing in again to the same account replaces its token instead of duplicating it.
    let existing = list
        .iter()
        .position(|a| a.provider == provider && a.host == host && a.login == login);
    let id = existing
        .map(|i| list[i].id.clone())
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    entry(&id)?
        .set_password(&token)
        .map_err(|e| Error::Other(format!("Could not save the token securely: {e}")))?;

    let account = Account {
        id,
        provider,
        host,
        login,
        name,
        is_default: list.is_empty() || existing.is_some_and(|i| list[i].is_default),
    };
    match existing {
        Some(i) => list[i] = account.clone(),
        None => list.push(account.clone()),
    }
    save(app, &list)?;
    Ok(account)
}

/// OAuth app client ID for browser sign-in. Built in at compile time
/// (`GRAFIT_GITHUB_CLIENT_ID`) or supplied by the user / admin for self-hosted servers.
pub fn builtin_client_id() -> Option<&'static str> {
    option_env!("GRAFIT_GITHUB_CLIENT_ID").filter(|s| !s.is_empty())
}

#[tauri::command]
pub fn github_client_id() -> Option<String> {
    builtin_client_id().map(str::to_string)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub interval: u64,
    pub expires_in: u64,
}

fn oauth_client() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent("Grafit")
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| Error::Other(e.to_string()))
}

fn pick_client_id(client_id: Option<String>) -> Result<String> {
    client_id
        .filter(|c| !c.trim().is_empty())
        .map(|c| c.trim().to_string())
        .or_else(|| builtin_client_id().map(str::to_string))
        .ok_or_else(|| {
            Error::Other(
                "Browser sign-in needs an OAuth app client ID. Enter one in the sign-in dialog, or sign in with a token.".into(),
            )
        })
}

/// Step 1 of the OAuth device flow: GitHub shows a short code the user types in the browser.
#[tauri::command]
pub async fn github_device_start(host: String, client_id: Option<String>) -> Result<DeviceCode> {
    let host = normalize_host(&host);
    let client_id = pick_client_id(client_id)?;
    let resp = oauth_client()?
        .post(format!("https://{host}/login/device/code"))
        .header("Accept", "application/json")
        .form(&[
            ("client_id", client_id.as_str()),
            ("scope", "repo read:org workflow"),
        ])
        .send()
        .await
        .map_err(|e| Error::Other(format!("Could not reach {host}: {e}")))?;
    let v: serde_json::Value = resp.json().await.map_err(|e| Error::Other(e.to_string()))?;
    if let Some(err) = v["error"].as_str() {
        let desc = v["error_description"].as_str().unwrap_or(err);
        return Err(Error::Other(format!("{host}: {desc}")));
    }
    Ok(DeviceCode {
        device_code: v["device_code"].as_str().unwrap_or("").to_string(),
        user_code: v["user_code"].as_str().unwrap_or("").to_string(),
        verification_uri: v["verification_uri"]
            .as_str()
            .unwrap_or("https://github.com/login/device")
            .to_string(),
        interval: v["interval"].as_u64().unwrap_or(5),
        expires_in: v["expires_in"].as_u64().unwrap_or(900),
    })
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase", tag = "state")]
pub enum DevicePoll {
    Pending { slow_down: bool },
    Done { account: Account },
}

/// Step 2: poll until the user approves in the browser, then save the account.
#[tauri::command]
pub async fn github_device_poll(
    app: AppHandle,
    state: State<'_, Accounts>,
    host: String,
    device_code: String,
    client_id: Option<String>,
) -> Result<DevicePoll> {
    let host = normalize_host(&host);
    let client_id = pick_client_id(client_id)?;
    let resp = oauth_client()?
        .post(format!("https://{host}/login/oauth/access_token"))
        .header("Accept", "application/json")
        .form(&[
            ("client_id", client_id.as_str()),
            ("device_code", device_code.as_str()),
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
        ])
        .send()
        .await
        .map_err(|e| Error::Other(format!("Could not reach {host}: {e}")))?;
    let v: serde_json::Value = resp.json().await.map_err(|e| Error::Other(e.to_string()))?;
    match v["error"].as_str() {
        Some("authorization_pending") => return Ok(DevicePoll::Pending { slow_down: false }),
        Some("slow_down") => return Ok(DevicePoll::Pending { slow_down: true }),
        Some("expired_token") => {
            return Err(Error::Other(
                "The code expired. Start the sign-in again.".into(),
            ));
        }
        Some("access_denied") => {
            return Err(Error::Other("Sign-in was cancelled in the browser.".into()));
        }
        Some(other) => {
            let desc = v["error_description"].as_str().unwrap_or(other);
            return Err(Error::Other(desc.to_string()));
        }
        None => {}
    }
    let token = v["access_token"]
        .as_str()
        .ok_or_else(|| Error::Other("GitHub did not return a token".into()))?;
    let account = store_account(&app, &state, Provider::Github, &host, token).await?;
    Ok(DevicePoll::Done { account })
}

#[tauri::command]
pub fn account_remove(app: AppHandle, state: State<'_, Accounts>, id: String) -> Result<()> {
    let mut list = state.0.lock().map_err(|e| Error::Other(e.to_string()))?;
    let was_default = list.iter().any(|a| a.id == id && a.is_default);
    list.retain(|a| a.id != id);
    if was_default {
        if let Some(first) = list.first_mut() {
            first.is_default = true;
        }
    }
    if let Ok(e) = entry(&id) {
        let _ = e.delete_credential();
    }
    save(&app, &list)
}

#[tauri::command]
pub fn account_set_default(app: AppHandle, state: State<'_, Accounts>, id: String) -> Result<()> {
    let mut list = state.0.lock().map_err(|e| Error::Other(e.to_string()))?;
    for a in list.iter_mut() {
        a.is_default = a.id == id;
    }
    save(&app, &list)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_hosts() {
        assert_eq!(normalize_host("https://GitHub.com/"), "github.com");
        assert_eq!(normalize_host(" gitlab.example.org "), "gitlab.example.org");
    }

    #[test]
    fn picks_api_endpoints() {
        assert_eq!(
            user_endpoint(Provider::Github, "github.com"),
            "https://api.github.com/user"
        );
        assert_eq!(
            user_endpoint(Provider::Github, "ghe.corp"),
            "https://ghe.corp/api/v3/user"
        );
        assert_eq!(
            user_endpoint(Provider::Gitlab, "gitlab.com"),
            "https://gitlab.com/api/v4/user"
        );
        assert_eq!(
            user_endpoint(Provider::Gitea, "codeberg.org"),
            "https://codeberg.org/api/v1/user"
        );
    }
}
