//! Against a real Gitea server over HTTPS: the credential helper for clone, push and fetch,
//! and the hosting API for repositories, pull requests, reviews and merges.
//!
//! Runs when `GRAFIT_GITEA_HOST` (for example `localhost:3443`), `GRAFIT_GITEA_TOKEN`
//! and `GRAFIT_GITEA_CA` (the server's certificate, PEM) are set; the Integration workflow
//! starts Gitea in Docker and sets them. Without them the test returns at once.

use std::path::Path;
use std::process::Command;

use grafit_lib::testing::forge::*;
use grafit_lib::testing::{GitEnv, repo, set_helper_exe, sync};

struct Server {
    host: String,
    token: String,
    login: String,
}

fn server() -> Option<Server> {
    let host = std::env::var("GRAFIT_GITEA_HOST").ok()?;
    let token = std::env::var("GRAFIT_GITEA_TOKEN").ok()?;
    let ca = std::env::var("GRAFIT_GITEA_CA").ok()?;
    // reqwest trusts the server through Grafit's own root-certificate setting, git through
    // the usual variable, exactly as a company with its own CA would set things up.
    net_configure(NetConfig {
        proxy: None,
        ca_file: Some(ca.clone()),
        offline: false,
    })
    .unwrap();
    // SAFETY: tests in this file run sequentially, before any thread reads the variable.
    unsafe { std::env::set_var("GIT_SSL_CAINFO", &ca) };
    set_helper_exe(env!("CARGO_BIN_EXE_grafit").into());
    Some(Server {
        host,
        token,
        login: String::new(),
    })
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn commit(dir: &Path, file: &str, text: &str, msg: &str) {
    std::fs::write(dir.join(file), text).unwrap();
    git(dir, &["add", file]);
    git(
        dir,
        &[
            "-c",
            "user.name=CI",
            "-c",
            "user.email=ci@example.com",
            "commit",
            "-m",
            msg,
        ],
    );
}

#[test]
fn gitea_end_to_end() {
    let Some(mut s) = server() else {
        // The Integration workflow sets this so a broken setup cannot pass silently.
        assert!(
            std::env::var("GRAFIT_REQUIRE_GITEA").is_err(),
            "GRAFIT_GITEA_HOST, GRAFIT_GITEA_TOKEN and GRAFIT_GITEA_CA must be set"
        );
        eprintln!("GRAFIT_GITEA_* not set; skipping the Gitea integration test");
        return;
    };
    tauri::async_runtime::block_on(async {
        // Sign-in check, as when adding an account.
        let (login, _) = current_user(Provider::Gitea, &s.host, &s.token)
            .await
            .expect("token works");
        s.login = login;
        let account = Account {
            id: "it".into(),
            provider: Provider::Gitea,
            host: s.host.clone(),
            login: s.login.clone(),
            name: None,
            is_default: true,
        };
        let bad = current_user(Provider::Gitea, &s.host, "not-a-token").await;
        assert!(bad.is_err(), "a wrong token is refused");

        // A private repository, so every git command below needs the token.
        let name = format!("grafit-it-{}", std::process::id());
        let (clone_url, _web) = Gitea
            .create_repo(
                &account,
                &s.token,
                &NewRepo {
                    name: name.clone(),
                    description: Some("Grafit integration test".into()),
                    private: true,
                    org: None,
                },
            )
            .await
            .expect("repository created");
        assert!(clone_url.starts_with("https://"), "{clone_url}");

        let env = || GitEnv::default().with_credentials(&s.host, &s.login, &s.token, 4);
        let work = tempfile::tempdir().unwrap();

        // Without credentials the private repository stays closed.
        let denied = repo::clone_with(&clone_url, work.path(), &[], &Default::default());
        assert!(
            denied.is_err(),
            "anonymous clone of a private repository must fail"
        );

        // Clone and push through Grafit's credential helper.
        let local = repo::clone_with(&clone_url, work.path(), &env(), &Default::default())
            .expect("clone with credentials");
        let dir = Path::new(&local.path).to_path_buf();
        git(&dir, &["checkout", "-b", "main"]);
        commit(&dir, "README.md", "# Test\n", "Initial commit");
        sync::push(&dir, false, false, &env()).expect("push main");

        git(&dir, &["checkout", "-b", "feature/greeting"]);
        commit(
            &dir,
            "README.md",
            "# Test\n\nHello from Grafit.\n",
            "Add a greeting",
        );
        commit(&dir, "app.txt", "one\ntwo\n", "Add app.txt");
        sync::push(&dir, false, false, &env()).expect("push feature branch");

        let t = Target {
            provider: Provider::Gitea,
            api: api_base(Provider::Gitea, &s.host),
            owner: s.login.clone(),
            name: name.clone(),
            token: Some(s.token.clone()),
            account: Some(account.clone()),
            host: s.host.clone(),
            web_url: format!("https://{}/{}/{}", s.host, s.login, name),
        };

        // Pull request: open, read with patches, review, comment on a line, merge.
        let url = Gitea
            .create_pull(
                &t,
                &NewPull {
                    title: "Add a greeting".into(),
                    body: Some("Opened by the integration test".into()),
                    head: "feature/greeting".into(),
                    base: "main".into(),
                    draft: false,
                },
            )
            .await
            .expect("pull request created");
        let open = Gitea.pulls(&t, "open").await.unwrap();
        let pr = open
            .iter()
            .find(|p| url.ends_with(&format!("/{}", p.number)))
            .expect("listed");
        assert_eq!(
            (pr.head.as_str(), pr.base.as_str()),
            ("feature/greeting", "main")
        );

        let detail = Gitea.pull_detail(&t, pr.number).await.unwrap();
        let paths: Vec<_> = detail.files.iter().map(|f| f.path.as_str()).collect();
        assert!(
            paths.contains(&"README.md") && paths.contains(&"app.txt"),
            "{paths:?}"
        );
        let readme = detail.files.iter().find(|f| f.path == "README.md").unwrap();
        assert!(
            readme
                .patch
                .as_deref()
                .unwrap_or("")
                .contains("+Hello from Grafit.")
        );

        Gitea
            .review(&t, pr.number, ReviewEvent::Comment, "Looks good")
            .await
            .expect("review comment");
        Gitea
            .line_comment(&t, pr.number, "app.txt", 2, false, "Why two?")
            .await
            .expect("line comment");
        Gitea
            .merge(&t, pr.number, MergeMethod::Squash)
            .await
            .expect("merge");
        let closed = Gitea.pulls(&t, "closed").await.unwrap();
        assert!(
            closed.iter().any(|p| p.number == pr.number),
            "merged PR is closed"
        );

        // Pull the merge back through the helper.
        git(&dir, &["checkout", "main"]);
        sync::pull(&dir, sync::PullMode::FfOnly, &env()).expect("pull");
        assert!(
            std::fs::read_to_string(dir.join("app.txt"))
                .unwrap()
                .contains("two")
        );

        assert!(Gitea.issues(&t, "open").await.unwrap().is_empty());
        assert!(Gitea.releases(&t).await.unwrap().is_empty());
    });
}
