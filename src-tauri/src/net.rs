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
    if let Some(p) = c.proxy.filter(|p| !p.trim().is_empty()) {
        let p = p.trim().to_string();
        env.push(("HTTPS_PROXY".into(), p.clone()));
        env.push(("HTTP_PROXY".into(), p.clone()));
        env.push(("ALL_PROXY".into(), p));
    }
    if let Some(f) = c.ca_file.filter(|f| !f.trim().is_empty()) {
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
            ca_file: None,
            offline: false,
        })
        .unwrap();
        assert!(
            git_env()
                .iter()
                .any(|(k, v)| k == "HTTPS_PROXY" && v == "http://proxy.local:3128")
        );
        assert!(client(5).is_ok());
        net_configure(NetConfig {
            proxy: None,
            ca_file: None,
            offline: true,
        })
        .unwrap();
        assert!(client(5).is_err());
        assert!(
            net_configure(NetConfig {
                proxy: None,
                ca_file: Some("/no/such/file.pem".into()),
                offline: false
            })
            .is_err()
        );
        net_configure(NetConfig::default()).unwrap();
    }
}
