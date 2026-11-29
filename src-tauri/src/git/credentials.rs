//! Credentials for git network commands without putting the token in git's environment.
//!
//! Earlier versions passed an `Authorization` header through `GIT_CONFIG_VALUE_*`. Git hands
//! its whole environment to hooks, so a `pre-push` hook could read the header. Now Grafit
//! itself is the credential helper for the one host the command talks to:
//!
//! 1. Before a git command Grafit registers a *grant*: host, login, token and a random
//!    256-bit ticket, valid for a few requests.
//! 2. The git environment carries only the ticket, the port of a loopback server and a
//!    `credential.https://<host>.helper` entry that runs `grafit --git-credential`.
//! 3. When git (or Git LFS) needs a password it runs the helper, which asks the loopback
//!    server with the ticket and prints the answer in git's credential format.
//! 4. The grant is removed as soon as the git command returns ([`GitEnv`] is dropped), and
//!    it is spent after its allowed number of requests: a plain fetch or push asks once,
//!    before any hook runs, so a hook started later finds nothing to take.
//!
//! The token is never in an environment variable, a command-line argument or the log.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

pub const ARG: &str = "--git-credential";
const PORT_VAR: &str = "GRAFIT_CREDENTIAL_PORT";
const TICKET_VAR: &str = "GRAFIT_CREDENTIAL_TICKET";

struct Grant {
    host: String,
    login: String,
    token: String,
    uses_left: u32,
}

struct Server {
    port: u16,
    grants: Mutex<HashMap<String, Grant>>,
}

static SERVER: OnceLock<Option<Server>> = OnceLock::new();

fn server() -> Option<&'static Server> {
    SERVER
        .get_or_init(|| {
            let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).ok()?;
            let port = listener.local_addr().ok()?.port();
            std::thread::Builder::new()
                .name("grafit-credentials".into())
                .spawn(move || {
                    for stream in listener.incoming().flatten() {
                        let _ = serve(stream);
                    }
                })
                .ok()?;
            Some(Server {
                port,
                grants: Mutex::new(HashMap::new()),
            })
        })
        .as_ref()
}

fn serve(mut stream: TcpStream) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut reader = BufReader::new(stream.try_clone()?.take(16 * 1024));
    let mut ticket = String::new();
    reader.read_line(&mut ticket)?;
    let attrs = read_attrs(&mut reader)?;
    let answer = answer(ticket.trim(), &attrs).unwrap_or_default();
    stream.write_all(answer.as_bytes())?;
    // Close politely: end our side, then wait for the helper to end its side. Closing
    // outright can reset the connection on Windows before the answer has been read.
    stream.shutdown(Shutdown::Write)?;
    let _ = std::io::copy(&mut reader, &mut std::io::sink());
    Ok(())
}

/// Reads `key=value` lines up to a blank line or the end, as git's credential protocol does.
fn read_attrs(reader: &mut impl BufRead) -> std::io::Result<HashMap<String, String>> {
    let mut attrs = HashMap::new();
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let l = line.trim_end_matches(['\r', '\n']);
        if l.is_empty() {
            break;
        }
        if let Some((k, v)) = l.split_once('=') {
            attrs.insert(k.to_string(), v.to_string());
        }
    }
    Ok(attrs)
}

/// Constant-time comparison, so a wrong ticket gives no timing hint about the right one.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
}

fn answer(ticket: &str, attrs: &HashMap<String, String>) -> Option<String> {
    let server = server()?;
    let mut grants = server.grants.lock().ok()?;
    let key = grants.keys().find(|k| same(k, ticket))?.clone();
    let grant = grants.get_mut(&key)?;
    if attrs.get("protocol").map(String::as_str) != Some("https") {
        return None;
    }
    let host = attrs.get("host")?.to_ascii_lowercase();
    if host != grant.host {
        return None;
    }
    if grant.uses_left == 0 {
        return None;
    }
    grant.uses_left -= 1;
    Some(format!(
        "username={}\npassword={}\n",
        grant.login, grant.token
    ))
}

fn new_ticket() -> String {
    // Two v4 UUIDs: 244 random bits from the OS generator.
    format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    )
}

static HELPER_EXE: OnceLock<std::path::PathBuf> = OnceLock::new();

/// Uses another executable as the helper; integration tests point it at the built app.
#[doc(hidden)]
pub fn set_helper_exe(path: std::path::PathBuf) {
    let _ = HELPER_EXE.set(path);
}

/// The command git runs as the helper: this executable with [`ARG`].
fn helper_command() -> Option<String> {
    let exe = match HELPER_EXE.get() {
        Some(p) => p.clone(),
        None => std::env::current_exe().ok()?,
    };
    let exe = dunce::simplified(&exe).to_string_lossy().replace('\\', "/");
    if exe.contains('"') {
        return None;
    }
    Some(format!("!\"{exe}\" {ARG}"))
}

/// Environment for one git command. Dropping it revokes the credentials it carries.
#[derive(Default)]
pub struct GitEnv {
    vars: Vec<(String, String)>,
    ticket: Option<String>,
}

impl GitEnv {
    pub fn new(vars: Vec<(String, String)>) -> Self {
        Self { vars, ticket: None }
    }

    /// Lets git authenticate to `host` as `login` with `token`, `uses` times at most.
    pub fn with_credentials(mut self, host: &str, login: &str, token: &str, uses: u32) -> Self {
        let (Some(server), Some(helper)) = (server(), helper_command()) else {
            return self;
        };
        let host = host.to_ascii_lowercase();
        let ticket = new_ticket();
        if let Ok(mut g) = server.grants.lock() {
            g.insert(
                ticket.clone(),
                Grant {
                    host: host.clone(),
                    login: login.to_string(),
                    token: token.to_string(),
                    uses_left: uses.max(1),
                },
            );
        }
        self.vars.extend([
            // An empty helper resets the list, so a system helper (Git Credential Manager,
            // osxkeychain) neither answers for this host nor stores Grafit's token.
            ("GIT_CONFIG_COUNT".into(), "2".into()),
            ("GIT_CONFIG_KEY_0".into(), "credential.helper".into()),
            ("GIT_CONFIG_VALUE_0".into(), String::new()),
            (
                "GIT_CONFIG_KEY_1".into(),
                format!("credential.https://{host}.helper"),
            ),
            ("GIT_CONFIG_VALUE_1".into(), helper),
            (PORT_VAR.into(), server.port.to_string()),
            (TICKET_VAR.into(), ticket.clone()),
        ]);
        self.ticket = Some(ticket);
        self
    }

    pub fn vars(&self) -> &[(String, String)] {
        &self.vars
    }

    pub fn extend(&mut self, more: impl IntoIterator<Item = (String, String)>) {
        self.vars.extend(more);
    }
}

impl std::ops::Deref for GitEnv {
    type Target = [(String, String)];
    fn deref(&self) -> &Self::Target {
        &self.vars
    }
}

impl Drop for GitEnv {
    fn drop(&mut self) {
        if let (Some(t), Some(s)) = (self.ticket.take(), server())
            && let Ok(mut g) = s.grants.lock()
        {
            g.remove(&t);
        }
    }
}

/// The variables without anything that grants credentials (proxy settings stay).
pub fn without_credentials(vars: &[(String, String)]) -> Vec<(String, String)> {
    vars.iter()
        .filter(|(k, _)| !k.starts_with("GIT_CONFIG_") && !k.starts_with("GRAFIT_CREDENTIAL_"))
        .cloned()
        .collect()
}

/// Whether the repository stores files in Git LFS (its filters need credentials too).
pub fn uses_lfs(repo: &Path) -> bool {
    std::fs::read_to_string(repo.join(".gitattributes"))
        .map(|a| a.contains("filter=lfs"))
        .unwrap_or(false)
}

/// How many credential requests a command in `repo` may make: one for git itself, more
/// when Git LFS (its own requests from hooks and filters) or submodules take part.
pub fn uses_for(repo: &Path) -> u32 {
    let mut uses = 1;
    if uses_lfs(repo) {
        uses += 8;
    }
    let modules = std::fs::read_to_string(repo.join(".gitmodules")).unwrap_or_default();
    uses += modules.matches("[submodule").count() as u32;
    uses
}

/// Entry point when git runs Grafit as a credential helper (`grafit --git-credential get`).
/// Returns the process exit code.
pub fn helper_main(action: Option<&str>) -> i32 {
    let mut input = BufReader::new(std::io::stdin().lock());
    let attrs = read_attrs(&mut input).unwrap_or_default();
    // "store" and "erase" are notifications; Grafit keeps tokens in the OS keychain itself.
    if action != Some("get") {
        return 0;
    }
    let (Ok(port), Ok(ticket)) = (std::env::var(PORT_VAR), std::env::var(TICKET_VAR)) else {
        return 0;
    };
    let Ok(port) = port.parse::<u16>() else {
        return 0;
    };
    match ask(port, &ticket, &attrs) {
        Ok(answer) => {
            let mut out = std::io::stdout().lock();
            let _ = out.write_all(answer.as_bytes());
            let _ = out.flush();
            0
        }
        Err(_) => 0,
    }
}

fn ask(port: u16, ticket: &str, attrs: &HashMap<String, String>) -> std::io::Result<String> {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_secs(5))?;
    s.set_read_timeout(Some(Duration::from_secs(10)))?;
    let mut req = format!("{ticket}\n");
    for key in ["protocol", "host", "path", "username"] {
        if let Some(v) = attrs.get(key) {
            req.push_str(&format!("{key}={v}\n"));
        }
    }
    req.push('\n');
    s.write_all(req.as_bytes())?;
    let mut answer = String::new();
    s.read_to_string(&mut answer)?;
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attrs(host: &str) -> HashMap<String, String> {
        HashMap::from([
            ("protocol".to_string(), "https".to_string()),
            ("host".to_string(), host.to_string()),
        ])
    }

    #[test]
    fn grant_answers_its_host_a_limited_number_of_times() {
        let env = GitEnv::default().with_credentials("GitHub.com", "me", "tok-123", 2);
        let ticket = env
            .vars()
            .iter()
            .find(|(k, _)| k == TICKET_VAR)
            .map(|(_, v)| v.clone())
            .expect("ticket");
        let port = server().unwrap().port;

        assert_eq!(
            ask(port, &ticket, &attrs("evil.example")).unwrap(),
            "",
            "other hosts get nothing"
        );
        assert_eq!(ask(port, "wrong", &attrs("github.com")).unwrap(), "");
        assert_eq!(
            ask(port, &ticket, &attrs("github.com")).unwrap(),
            "username=me\npassword=tok-123\n"
        );
        assert!(!ask(port, &ticket, &attrs("github.com")).unwrap().is_empty());
        assert_eq!(
            ask(port, &ticket, &attrs("github.com")).unwrap(),
            "",
            "spent after two uses"
        );
    }

    #[test]
    fn dropping_the_env_revokes_the_grant() {
        let env = GitEnv::default().with_credentials("gitlab.com", "me", "tok-9", 5);
        let ticket = env
            .vars()
            .iter()
            .find(|(k, _)| k == TICKET_VAR)
            .map(|(_, v)| v.clone())
            .unwrap();
        drop(env);
        let port = server().unwrap().port;
        assert_eq!(ask(port, &ticket, &attrs("gitlab.com")).unwrap(), "");
    }

    #[test]
    fn token_is_not_in_the_environment() {
        let env = GitEnv::default().with_credentials("github.com", "me", "s3cret-token", 1);
        use base64::Engine;
        let b64 = base64::engine::general_purpose::STANDARD.encode("me:s3cret-token");
        for (k, v) in env.vars() {
            assert!(
                !v.contains("s3cret-token") && !v.contains(&b64),
                "{k} leaks it"
            );
        }
    }

    #[test]
    fn counts_lfs_and_submodules() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(uses_for(d.path()), 1);
        std::fs::write(
            d.path().join(".gitattributes"),
            "*.psd filter=lfs diff=lfs\n",
        )
        .unwrap();
        std::fs::write(
            d.path().join(".gitmodules"),
            "[submodule \"a\"]\n\tpath = a\n[submodule \"b\"]\n\tpath = b\n",
        )
        .unwrap();
        assert_eq!(uses_for(d.path()), 11);
    }
}
