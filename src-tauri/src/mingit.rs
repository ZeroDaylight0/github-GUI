//! A portable Git for computers without one: MinGit from the Git for Windows project,
//! checked against the SHA-256 published with the release and unpacked into
//! `%LOCALAPPDATA%\Grafit\git`, which the git locator already looks in.

use std::path::Path;

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::error::{Error, Result};
use crate::git::runner::{self, GitBinary};

const RELEASES: &str = "https://api.github.com/repos/git-for-windows/git/releases/latest";

fn arch() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "arm64"
    } else if cfg!(target_arch = "x86") {
        "32"
    } else {
        "64"
    }
}

/// The plain MinGit archive for this architecture (not the BusyBox variant).
fn pick_asset<'a>(release: &'a Value, arch: &str) -> Option<(&'a str, &'a str)> {
    let suffix = format!("-{arch}-bit.zip");
    release["assets"].as_array()?.iter().find_map(|a| {
        let name = a["name"].as_str()?;
        let plain = name.starts_with("MinGit-") && !name.contains("busybox");
        (plain && name.ends_with(&suffix))
            .then(|| a["browser_download_url"].as_str().map(|u| (name, u)))
            .flatten()
    })
}

/// The release notes list every file with its SHA-256 in a table.
fn published_hash(notes: &str, file: &str) -> Option<String> {
    notes.lines().find(|l| l.contains(file)).and_then(|l| {
        l.split(|c: char| !c.is_ascii_hexdigit())
            .find(|w| w.len() == 64)
            .map(str::to_ascii_lowercase)
    })
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn unpack(zip: &Path, into: &Path) -> Result<()> {
    std::fs::create_dir_all(into)?;
    // bsdtar ships with Windows 10 and later and reads zip archives.
    let tar = std::env::var_os("SystemRoot")
        .map(|r| Path::new(&r).join("System32").join("tar.exe"))
        .filter(|p| p.exists())
        .unwrap_or_else(|| "tar".into());
    let out = std::process::Command::new(tar)
        .arg("-xf")
        .arg(zip)
        .arg("-C")
        .arg(into)
        .output()?;
    if !out.status.success() {
        return Err(Error::Other(format!(
            "Could not unpack Git: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(())
}

#[tauri::command]
pub async fn mingit_install() -> Result<GitBinary> {
    if !cfg!(windows) {
        return Err(Error::Other(
            "Portable Git is for Windows. Install git with your package manager.".into(),
        ));
    }
    let client = crate::net::client(600)?;
    let host = "github.com";
    let release: Value = client
        .get(RELEASES)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| crate::hosting::http::unreachable(host, e))?
        .error_for_status()
        .map_err(|e| Error::Other(e.to_string()))?
        .json()
        .await
        .map_err(|e| Error::Other(e.to_string()))?;
    let (name, url) = pick_asset(&release, arch())
        .ok_or_else(|| Error::Other("The latest Git for Windows release has no MinGit.".into()))?;
    let expected =
        published_hash(release["body"].as_str().unwrap_or(""), name).ok_or_else(|| {
            Error::Other(format!(
                "No published checksum for {name}; not installing it."
            ))
        })?;
    let bytes = client
        .get(url)
        .send()
        .await
        .map_err(|e| crate::hosting::http::unreachable(host, e))?
        .error_for_status()
        .map_err(|e| Error::Other(e.to_string()))?
        .bytes()
        .await
        .map_err(|e| Error::Other(e.to_string()))?;
    if sha256_hex(&bytes) != expected {
        return Err(Error::Other(format!(
            "{name} does not match its published checksum; it was not installed."
        )));
    }
    let name = name.to_string();
    tauri::async_runtime::spawn_blocking(move || {
        let dir = runner::bundled_dir()
            .ok_or_else(|| Error::Other("No local app data folder.".into()))?;
        let parent = dir.parent().unwrap_or(&dir).to_path_buf();
        std::fs::create_dir_all(&parent)?;
        let zip = parent.join(&name);
        std::fs::write(&zip, &bytes)?;
        let fresh = parent.join("git.new");
        let _ = std::fs::remove_dir_all(&fresh);
        let unpacked = unpack(&zip, &fresh);
        let _ = std::fs::remove_file(&zip);
        unpacked?;
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::rename(&fresh, &dir)?;
        runner::probe_bundled()
            .ok_or_else(|| Error::Other("Git was unpacked but does not start.".into()))
    })
    .await
    .map_err(|e| Error::Other(e.to_string()))?
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTES: &str = "Filename | SHA-256\n-------- | -----------\n\
        Git-2.47.1-64-bit.exe | 1111111111111111111111111111111111111111111111111111111111111111\n\
        MinGit-2.47.1-64-bit.zip | ABCDEFABCDEFABCDEFABCDEFABCDEFABCDEFABCDEFABCDEFABCDEFABCDEFABCD\n\
        MinGit-2.47.1-busybox-64-bit.zip | 2222222222222222222222222222222222222222222222222222222222222222\n";

    #[test]
    fn picks_plain_mingit_and_its_published_hash() {
        let release = serde_json::json!({ "assets": [
            { "name": "MinGit-2.47.1-busybox-64-bit.zip", "browser_download_url": "b" },
            { "name": "MinGit-2.47.1-32-bit.zip", "browser_download_url": "x86" },
            { "name": "MinGit-2.47.1-64-bit.zip", "browser_download_url": "x64" },
        ]});
        assert_eq!(
            pick_asset(&release, "64"),
            Some(("MinGit-2.47.1-64-bit.zip", "x64"))
        );
        assert_eq!(
            pick_asset(&release, "32"),
            Some(("MinGit-2.47.1-32-bit.zip", "x86"))
        );
        assert_eq!(pick_asset(&release, "arm64"), None);
        assert_eq!(
            published_hash(NOTES, "MinGit-2.47.1-64-bit.zip").as_deref(),
            Some("abcdefabcdefabcdefabcdefabcdefabcdefabcdefabcdefabcdefabcdefabcd")
        );
        assert_eq!(published_hash(NOTES, "MinGit-9.zip"), None);
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
