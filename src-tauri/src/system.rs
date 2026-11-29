//! Integration with the rest of the computer: editors, terminals, SSH keys,
//! the admin policy file and saving text files the user picked.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;

use crate::error::{Error, Result};

fn no_window(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

/// Central configuration an administrator can deploy:
/// `%ProgramData%\Grafit\policy.json` on Windows, `/etc/grafit/policy.json` on Linux.
pub fn policy_path() -> PathBuf {
    if cfg!(windows) {
        let base = std::env::var_os("ProgramData")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
        base.join("Grafit").join("policy.json")
    } else {
        PathBuf::from("/etc/grafit/policy.json")
    }
}

#[tauri::command]
pub fn admin_policy() -> Option<serde_json::Value> {
    let text = std::fs::read_to_string(policy_path()).ok()?;
    serde_json::from_str(&text).ok()
}

#[tauri::command]
pub fn save_text(path: PathBuf, text: String) -> Result<()> {
    std::fs::write(path, text)?;
    Ok(())
}

#[tauri::command]
pub fn reveal_folder(path: PathBuf) -> Result<()> {
    tauri_plugin_opener::open_path(path.to_string_lossy().to_string(), None::<&str>)
        .map_err(|e| Error::Other(e.to_string()))
}

/// Opens a folder (and optionally a file at a line) in an editor found on PATH.
#[tauri::command]
pub fn open_in_editor(
    path: PathBuf,
    editor: String,
    file: Option<String>,
    line: Option<u32>,
) -> Result<()> {
    let allowed = [
        "code", "codium", "cursor", "idea", "webstorm", "pycharm", "rider", "subl", "zed",
        "nvim-qt",
    ];
    if !allowed.contains(&editor.as_str()) {
        return Err(Error::Other(format!("Unknown editor: {editor}")));
    }
    let bin = which::which(&editor).map_err(|_| {
        Error::Other(format!(
            "{editor} was not found. Install it or add it to PATH."
        ))
    })?;
    let mut cmd = Command::new(bin);
    cmd.current_dir(&path);
    match (file, line, editor.as_str()) {
        (Some(f), Some(l), "code" | "codium" | "cursor") => {
            cmd.arg(&path)
                .arg("--goto")
                .arg(format!("{}:{l}", path.join(f).display()));
        }
        (Some(f), Some(l), "idea" | "webstorm" | "pycharm" | "rider") => {
            cmd.arg("--line").arg(l.to_string()).arg(path.join(f));
        }
        (Some(f), _, _) => {
            cmd.arg(&path).arg(path.join(f));
        }
        _ => {
            cmd.arg(&path);
        }
    }
    no_window(&mut cmd)
        .spawn()
        .map_err(|e| Error::Other(e.to_string()))?;
    Ok(())
}

/// Editors that are installed (found on PATH), for the "Open in" menu.
#[tauri::command]
pub fn installed_editors() -> Vec<String> {
    [
        "code", "cursor", "codium", "idea", "webstorm", "pycharm", "rider", "subl", "zed",
    ]
    .into_iter()
    .filter(|e| which::which(e).is_ok())
    .map(str::to_string)
    .collect()
}

#[tauri::command]
pub fn open_terminal(path: PathBuf) -> Result<()> {
    #[cfg(windows)]
    {
        if which::which("wt").is_ok() {
            Command::new("wt").arg("-d").arg(&path).spawn()?;
        } else {
            Command::new("cmd")
                .args(["/C", "start", "cmd", "/K", "cd", "/d"])
                .arg(&path)
                .spawn()?;
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let candidates: [(&str, &[&str]); 5] = [
            ("x-terminal-emulator", &[]),
            ("gnome-terminal", &["--working-directory"]),
            ("konsole", &["--workdir"]),
            ("xfce4-terminal", &["--working-directory"]),
            ("alacritty", &["--working-directory"]),
        ];
        for (bin, flag) in candidates {
            if which::which(bin).is_ok() {
                let mut cmd = Command::new(bin);
                cmd.current_dir(&path);
                if !flag.is_empty() {
                    cmd.args(flag).arg(&path);
                }
                cmd.spawn()?;
                return Ok(());
            }
        }
        Err(Error::Other("No terminal emulator was found".into()))
    }
}

/// Opens a terminal in `path` that starts `command` and stays open afterwards. Used for
/// the command-line tool the user chose for a task workspace.
pub fn terminal_with(path: &Path, command: &str) -> Result<()> {
    if command.trim().is_empty() || command.contains(['\n', '\0']) {
        return Err(Error::Other("Enter a single command".into()));
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // A new console of its own; cmd receives the line exactly as typed.
        const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
        Command::new("cmd")
            .raw_arg("/D /S /K")
            .raw_arg(format!("\"{command}\""))
            .current_dir(path)
            .creation_flags(CREATE_NEW_CONSOLE)
            .spawn()?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        let quoted = path.to_string_lossy().replace('\'', "'\\''");
        let line = format!("cd '{quoted}' && {command}")
            .replace('\\', "\\\\")
            .replace('"', "\\\"");
        Command::new("osascript")
            .arg("-e")
            .arg(format!(
                "tell application \"Terminal\" to do script \"{line}\""
            ))
            .spawn()?;
        Ok(())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let line = format!("{command}; exec \"${{SHELL:-sh}}\"");
        let candidates: [(&str, &str); 5] = [
            ("x-terminal-emulator", "-e"),
            ("gnome-terminal", "--"),
            ("konsole", "-e"),
            ("xfce4-terminal", "-x"),
            ("alacritty", "-e"),
        ];
        for (bin, flag) in candidates {
            if which::which(bin).is_ok() {
                Command::new(bin)
                    .current_dir(path)
                    .args([flag, "sh", "-c", &line])
                    .spawn()?;
                return Ok(());
            }
        }
        Err(Error::Other("No terminal emulator was found".into()))
    }
}

// ---- SSH keys ---------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SshKey {
    pub name: String,
    pub path: String,
    pub kind: String,
    pub comment: String,
    /// The whole public key line, for uploading.
    pub public: String,
}

fn ssh_dir() -> Result<PathBuf> {
    Ok(dirs::home_dir()
        .ok_or_else(|| Error::Other("No home folder".into()))?
        .join(".ssh"))
}

pub fn read_keys(dir: &Path) -> Vec<SshKey> {
    let mut keys: Vec<SshKey> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter(|e| e.path().extension().is_some_and(|x| x == "pub"))
                .filter_map(|e| {
                    let public = std::fs::read_to_string(e.path()).ok()?.trim().to_string();
                    let mut parts = public.split_whitespace();
                    let kind = parts.next()?.to_string();
                    parts.next()?;
                    let comment = parts.collect::<Vec<_>>().join(" ");
                    Some(SshKey {
                        name: e.file_name().to_string_lossy().into_owned(),
                        path: e.path().to_string_lossy().into_owned(),
                        kind,
                        comment,
                        public,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    keys.sort_by(|a, b| a.name.cmp(&b.name));
    keys
}

#[tauri::command]
pub fn ssh_keys() -> Result<Vec<SshKey>> {
    Ok(read_keys(&ssh_dir()?))
}

/// Creates a new ed25519 key pair with `ssh-keygen` (never overwrites an existing key).
/// With `security_key`, the private key lives on a FIDO2 hardware key (YubiKey and
/// similar, `ed25519-sk`): ssh-keygen asks to touch the key while it is created.
#[tauri::command]
pub fn ssh_generate(
    comment: String,
    passphrase: Option<String>,
    security_key: Option<bool>,
) -> Result<SshKey> {
    let sk = security_key.unwrap_or(false);
    let kind = if sk { "ed25519-sk" } else { "ed25519" };
    let base = if sk { "id_ed25519_sk" } else { "id_ed25519" };
    let dir = ssh_dir()?;
    std::fs::create_dir_all(&dir)?;
    let mut file = dir.join(base);
    let mut n = 1;
    while file.exists() || file.with_extension("pub").exists() {
        file = dir.join(format!(
            "{base}_grafit{}",
            if n == 1 { String::new() } else { n.to_string() }
        ));
        n += 1;
    }
    let keygen = which::which("ssh-keygen").map_err(|_| {
        Error::Other("ssh-keygen was not found. It comes with Git for Windows and OpenSSH.".into())
    })?;
    let mut cmd = Command::new(keygen);
    cmd.args([
        "-t",
        kind,
        "-q",
        "-C",
        comment.trim(),
        "-N",
        passphrase.as_deref().unwrap_or(""),
        "-f",
    ])
    .arg(&file);
    let out = no_window(&mut cmd).output()?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        if sk {
            return Err(Error::Other(format!(
                "Could not create the key on the security key. Plug it in, touch it when it blinks, and use OpenSSH 8.2 or newer. {err}"
            )));
        }
        return Err(Error::Other(err));
    }
    let pub_path = PathBuf::from(format!("{}.pub", file.display()));
    read_keys(&dir)
        .into_iter()
        .find(|k| Path::new(&k.path) == pub_path)
        .ok_or_else(|| Error::Other("The key was created but could not be read".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_public_keys() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("id_ed25519.pub"),
            "ssh-ed25519 AAAAC3Nza me@laptop\n",
        )
        .unwrap();
        std::fs::write(dir.path().join("id_ed25519"), "private").unwrap();
        std::fs::write(dir.path().join("notes.txt"), "x").unwrap();
        let keys = read_keys(dir.path());
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].kind, "ssh-ed25519");
        assert_eq!(keys[0].comment, "me@laptop");
    }

    #[test]
    fn policy_path_is_system_wide() {
        let p = policy_path();
        assert!(p.ends_with("policy.json"));
        assert!(p.to_string_lossy().contains("rafit"));
    }
}
