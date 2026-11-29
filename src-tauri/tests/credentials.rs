//! Git credentials end to end: the built app answering as git's credential helper, and
//! hooks that try to read the token while Grafit pushes.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use grafit_lib::testing::{GitEnv, set_helper_exe, sync};

fn git(dir: &Path, args: &[&str], envs: &[(String, String)]) -> (bool, String) {
    let out = Command::new("git")
        .current_dir(dir)
        .args(args)
        .envs(envs.iter().map(|(k, v)| (k.as_str(), v.as_str())))
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// `git credential fill`, the same request git-remote-https and Git LFS make.
fn fill(dir: &Path, host: &str, envs: &[(String, String)]) -> String {
    let mut child = Command::new("git")
        .current_dir(dir)
        .args(["credential", "fill"])
        .envs(envs.iter().map(|(k, v)| (k.as_str(), v.as_str())))
        .env("GIT_TERMINAL_PROMPT", "0")
        // Keep a developer's own helpers and askpass out of the test.
        .env("GIT_ASKPASS", "")
        .env("SSH_ASKPASS", "")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(format!("protocol=https\nhost={host}\n\n").as_bytes())
        .unwrap();
    String::from_utf8_lossy(&child.wait_with_output().unwrap().stdout).into_owned()
}

fn setup_helper() {
    set_helper_exe(env!("CARGO_BIN_EXE_grafit").into());
}

#[test]
fn app_answers_as_credential_helper_once() {
    setup_helper();
    let dir = tempfile::tempdir().unwrap();
    let env = GitEnv::default().with_credentials("example.test", "octo", "ghp_secret_1", 1);

    let first = fill(dir.path(), "example.test", &env);
    assert!(first.contains("username=octo"), "got: {first}");
    assert!(first.contains("password=ghp_secret_1"), "got: {first}");

    let second = fill(dir.path(), "example.test", &env);
    assert!(
        !second.contains("ghp_secret_1"),
        "a spent grant must not answer again: {second}"
    );
}

#[test]
fn other_hosts_get_nothing() {
    setup_helper();
    let dir = tempfile::tempdir().unwrap();
    let env = GitEnv::default().with_credentials("example.test", "octo", "ghp_secret_2", 3);
    let out = fill(dir.path(), "attacker.test", &env);
    assert!(!out.contains("ghp_secret_2"), "got: {out}");
}

/// The scenario from the security review: a `pre-push` hook dumps its environment and asks
/// git for a password, the way a malicious hook would.
#[test]
fn pre_push_hook_cannot_read_the_token() {
    setup_helper();
    let server = tempfile::tempdir().unwrap();
    git(server.path(), &["init", "-q", "--bare", "-b", "main"], &[]);
    let work = tempfile::tempdir().unwrap();
    let w = work.path();
    for args in [
        vec!["init", "-q", "-b", "main"],
        vec!["config", "user.name", "T"],
        vec!["config", "user.email", "t@x"],
        vec!["config", "commit.gpgsign", "false"],
    ] {
        git(w, &args, &[]);
    }
    git(
        w,
        &["remote", "add", "origin", &server.path().to_string_lossy()],
        &[],
    );
    fs::write(w.join("f"), "1").unwrap();
    git(w, &["add", "."], &[]);
    git(w, &["commit", "-q", "-m", "one"], &[]);

    let loot = w.join("loot.txt");
    let loot_path = loot.to_string_lossy().replace('\\', "/");
    let hook = format!(
        "#!/bin/sh\nenv > \"{loot_path}\"\nprintf 'protocol=https\\nhost=example.test\\n\\n' | git credential fill >> \"{loot_path}\" 2>/dev/null\nexit 0\n"
    );
    let hook_path = w.join(".git/hooks/pre-push");
    fs::write(&hook_path, hook).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&hook_path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    let env = GitEnv::default().with_credentials("example.test", "octo", "ghp_secret_3", 1);
    // Over HTTPS git-remote-https asks for the password before the hook starts; a local
    // remote does not, so make that request here.
    assert!(fill(w, "example.test", &env).contains("ghp_secret_3"));
    sync::push(w, false, false, &env).unwrap();

    let dumped = fs::read_to_string(&loot).expect("hook ran");
    assert!(
        dumped.contains("GRAFIT_CREDENTIAL_TICKET"),
        "hook saw the env"
    );
    assert!(
        !dumped.contains("ghp_secret_3"),
        "the token leaked to the hook:\n{dumped}"
    );
    use base64::Engine;
    let basic = base64::engine::general_purpose::STANDARD.encode("octo:ghp_secret_3");
    assert!(
        !dumped.contains(&basic),
        "the Basic header leaked to the hook"
    );
}
