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
    let host = normalize_host(&host);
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
    save(&app, &list)?;
    Ok(account)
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
