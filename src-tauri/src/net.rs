//! Network settings shared by git and the hosting API: proxy, corporate root
//! certificate and offline mode. The UI (or an admin policy) sets them at start-up.

use std::sync::RwLock;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetConfig {
    /// `http://host:port`, `socks5://host:port`; empty uses the system settings.
    pub proxy: Option<String>,
    /// How git signs in to the proxy: `basic`, `ntlm`, `negotiate` (Kerberos) or `anyauth`.
    /// Empty lets git pick. NTLM and Kerberos use the Windows or `kinit` sign-in when the
    /// proxy address carries no user.
    pub proxy_auth: Option<String>,
    /// PEM file with an extra root certificate (company TLS inspection).
    pub ca_file: Option<String>,
    /// No network access at all: no fetch, push, sign-in or API calls.
    pub offline: bool,
}

static NET: RwLock<Option<NetConfig>> = RwLock::new(None);

pub fn config() -> NetConfig {
    NET.read().ok().and_then(|c| c.clone()).unwrap_or_default()
}

#[tauri::command]
pub fn net_configure(config: NetConfig) -> Result<()> {
    if let Some(p) = config.proxy.as_deref().filter(|p| !p.trim().is_empty()) {
        reqwest::Proxy::all(p.trim())
            .map_err(|e| Error::Other(format!("Invalid proxy address: {e}")))?;
    }
    if let Some(m) = proxy_auth(&config)
        && !AUTH_METHODS.contains(&m.as_str())
    {
        return Err(Error::Other(format!(
            "Unknown proxy sign-in method {m}; use one of {}.",
            AUTH_METHODS.join(", ")
        )));
    }
    if let Some(f) = config.ca_file.as_deref().filter(|f| !f.trim().is_empty()) {
        let pem = std::fs::read(f.trim())
            .map_err(|e| Error::Other(format!("Cannot read the certificate file: {e}")))?;
        reqwest::Certificate::from_pem(&pem)
            .map_err(|e| Error::Other(format!("Not a PEM certificate: {e}")))?;
    }
    if let Ok(mut c) = NET.write() {
        *c = Some(config);
    }
    Ok(())
}

const AUTH_METHODS: [&str; 4] = ["anyauth", "basic", "ntlm", "negotiate"];

fn proxy_auth(c: &NetConfig) -> Option<String> {
    c.proxy_auth
        .as_deref()
        .map(|m| m.trim().to_ascii_lowercase())
        .filter(|m| !m.is_empty())
}

/// The proxy address git gets. For NTLM and Kerberos without a user in the address, an
/// empty `:@` makes libcurl sign in as the logged-in user instead of asking for a password.
fn git_proxy(proxy: &str, auth: Option<&str>) -> String {
    let single_sign_on = matches!(auth, Some("ntlm" | "negotiate"));
    match proxy.split_once("://") {
        Some((scheme, rest))
            if single_sign_on && !rest.split('/').next().unwrap_or("").contains('@') =>
        {
            format!("{scheme}://:@{rest}")
        }
        _ => proxy.to_string(),
    }
}

pub fn ensure_online() -> Result<()> {
    if config().offline {
        return Err(Error::Other(
            "Offline mode is on. Turn it off in Settings → Network to connect.".into(),
        ));
    }
    Ok(())
}

/// Environment for git network commands: proxy and extra root certificate.
pub fn git_env() -> Vec<(String, String)> {
    let c = config();
    let mut env = Vec::new();
    let auth = proxy_auth(&c);
    if let Some(p) = c.proxy.as_deref().filter(|p| !p.trim().is_empty()) {
        let p = git_proxy(p.trim(), auth.as_deref());
        if let Some(m) = &auth {
            env.push(("GIT_HTTP_PROXY_AUTHMETHOD".into(), m.clone()));
        }
        env.push(("HTTPS_PROXY".into(), p.clone()));
        env.push(("HTTP_PROXY".into(), p.clone()));
        env.push(("ALL_PROXY".into(), p));
    }
    if let Some(f) = c.ca_file.as_deref().filter(|f| !f.trim().is_empty()) {
        env.push(("GIT_SSL_CAINFO".into(), f.trim().to_string()));
    }
    env
}

/// HTTP client for API calls that honours proxy, certificate and offline mode.
pub fn client(timeout_secs: u64) -> Result<reqwest::Client> {
    ensure_online()?;
    let c = config();
    let mut b = reqwest::Client::builder()
        .user_agent(concat!("Grafit/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(timeout_secs));
    if let Some(p) = c.proxy.as_deref().filter(|p| !p.trim().is_empty()) {
        b = b.proxy(reqwest::Proxy::all(p.trim()).map_err(|e| Error::Other(e.to_string()))?);
    }
    if let Some(f) = c.ca_file.as_deref().filter(|f| !f.trim().is_empty()) {
        let pem = std::fs::read(f.trim())?;
        b = b.add_root_certificate(
            reqwest::Certificate::from_pem(&pem).map_err(|e| Error::Other(e.to_string()))?,
        );
    }
    b.build().map_err(|e| Error::Other(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_blocks_clients_and_proxy_reaches_git() {
        net_configure(NetConfig {
            proxy: Some("http://proxy.local:3128".into()),
            ..Default::default()
        })
        .unwrap();
        assert!(
            git_env()
                .iter()
                .any(|(k, v)| k == "HTTPS_PROXY" && v == "http://proxy.local:3128")
        );
        assert!(client(5).is_ok());
        net_configure(NetConfig {
            offline: true,
            ..Default::default()
        })
        .unwrap();
        assert!(client(5).is_err());
        assert!(
            net_configure(NetConfig {
                ca_file: Some("/no/such/file.pem".into()),
                ..Default::default()
            })
            .is_err()
        );
        assert!(
            net_configure(NetConfig {
                proxy_auth: Some("digest-ish".into()),
                ..Default::default()
            })
            .is_err()
        );
        net_configure(NetConfig::default()).unwrap();
    }

    #[test]
    fn ntlm_and_kerberos_proxies_sign_in_as_the_current_user() {
        assert_eq!(
            git_proxy("http://proxy.corp:8080", Some("negotiate")),
            "http://:@proxy.corp:8080"
        );
        assert_eq!(
            git_proxy("http://ivan:pw@proxy.corp:8080", Some("ntlm")),
            "http://ivan:pw@proxy.corp:8080"
        );
        assert_eq!(
            git_proxy("http://proxy.corp:8080", Some("basic")),
            "http://proxy.corp:8080"
        );
        assert_eq!(
            git_proxy("http://proxy.corp:8080", None),
            "http://proxy.corp:8080"
        );
    }
}
