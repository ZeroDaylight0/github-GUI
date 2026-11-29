# Architecture

Grafit is a [Tauri 2](https://tauri.app) app: a Rust core that runs git and talks to hosting APIs, and a Svelte 5 interface drawn by the system web view (WebView2 on Windows, WebKitGTK on Linux, WKWebView on macOS). This keeps the download small (about 8 MB) and memory low.

```
┌─────────────────────────── Svelte interface (src/) ───────────────────────────┐
│ routes/        page and layout                                                │
│ lib/components views, dialogs, panels                                         │
│ lib/stores     state: project, settings, accounts, notifications, shortcuts   │
│ lib/api.ts     typed calls into Rust ──── or lib/mock.ts in a plain browser   │
└──────────────────────────────────┬────────────────────────────────────────────┘
                                   │ Tauri commands (JSON)
┌──────────────────────────── Rust core (src-tauri/src) ────────────────────────┐
│ commands.rs    thin async wrappers, work runs off the UI thread               │
│ git/           runner (every git call, timing, command log), status, commit,  │
│                history, branches, ops, sync (fetch/pull/push), advanced       │
│                (hunks, conflicts, rebase, blame, worktrees, LFS, …), remote   │
│ accounts.rs    accounts and tokens in the OS keychain, device flow            │
│ oauth.rs       "Sign in with GitHub" in the browser (code flow + PKCE)        │
│ hosting/       one `Forge` trait, one module per service: github, gitlab,     │
│                gitea (Forgejo), bitbucket (Data Center), azure (DevOps Server)│
│ net.rs         proxy, root certificate, offline mode                          │
│ system.rs      editors, terminal, SSH keys, admin policy file                 │
│ watcher.rs     file system watching, debounced refresh                        │
└──────────────────────────────────┬────────────────────────────────────────────┘
                                   │
                         system git · HTTPS APIs
```

## Principles

- **Real git, never a reimplementation.** Grafit runs the git you have installed, so config, hooks, credential helpers, LFS and signing behave exactly as on the command line. Every call goes through `git/runner.rs` and shows up in the command log with its timing.
- **Secrets stay out of arguments and the environment.** Grafit is git's credential helper for the one host a command talks to (`git/credentials.rs`); git's environment holds only a short-lived ticket. See [SECURITY.md](SECURITY.md).
- **One trait per hosting service.** `hosting/mod.rs` defines `Forge` (pull requests, reviews, issues, CI runs and logs, releases, repositories, SSH keys) and the Tauri commands that dispatch to it. A service that lacks a feature keeps the default method, which says so, and reports it in `Features` so the UI can hide it. Adding a service is one new module.
- **The interface never waits on git.** Commands run on blocking worker threads; the file watcher coalesces bursts of changes into one refresh.
- **Big repositories stream.** `runner::stream` reads git's output record by record and can stop early, so history pages in and huge diffs are capped instead of loaded whole. Network commands report `--progress` lines to the status bar. The tracked file list is cached by an index stamp and only crosses into the interface when the index changed. Lists of files and commits render only the rows in view (`VirtualRows.svelte`). `git/scale.rs` turns on partial and sparse clones, FSMonitor, the untracked cache, `feature.manyFiles`, commit-graph and `git maintenance`.
- **One design system.** All colors, radii and timings are CSS variables (`lib/styles/tokens.css`). Appearance settings, Liquid Glass and high contrast only override those variables.
- **Demo backend.** `lib/mock.ts` implements the same API with sample data. It powers `npm run dev`, the web demo on GitHub Pages, screenshots and the end-to-end tests.

## Tests

- `cargo test` exercises every git feature against real temporary repositories (merge conflicts, interactive rebase, hunks, worktrees, patches, push and pull between local remotes).
- `npx playwright test` drives the interface in Chromium with the demo backend.
- `tests/e2e/scale.spec.ts` uses the demo backend's stress mode (300 000 files, 100 000 commits) to keep the lists virtual.
- CI runs both suites on Windows, Linux and macOS; releases are built by `.github/workflows/release.yml`.

## Enterprise configuration

Administrators can place a policy file at `%ProgramData%\Grafit\policy.json` (Windows) or `/etc/grafit/policy.json` (Linux). Values in it override user settings and are shown as "Set by your organization":

```json
{
  "offline": false,
  "proxy": "http://proxy.company.com:3128",
  "proxyAuth": "negotiate",
  "caFile": "C:\\certs\\company-root.pem",
  "checkUpdates": false,
  "defaultBranch": "main",
  "fetchOnOpen": true,
  "autoFetchMinutes": 15,
  "ticketUrl": "https://jira.company.com/browse/{id}",
  "confirmDangerous": true
}
```

`proxyAuth` is how git signs in to the proxy: `basic`, `ntlm`, `negotiate` (Kerberos) or empty to let git choose. With `ntlm` or `negotiate` and no user name in the proxy address, git signs in as the logged-in Windows user (or the `kinit` ticket on Linux and macOS). Hosting API calls go through open or basic-auth proxies only.

### Silent installation

Each Windows release has a per-machine MSI next to the per-user setup program:

```powershell
# MSI: installs for all users under Program Files; suits Intune, SCCM and Group Policy
msiexec /i grafit-v0.4.0-windows-x64.msi /qn /norestart
msiexec /x grafit-v0.4.0-windows-x64.msi /qn          # remove

# Setup program: installs for the current user only, no administrator rights
grafit-v0.4.0-windows-x64-setup.exe /S
```

The MSI keeps one upgrade code across versions, so installing a newer MSI replaces the old one. Pair it with the policy file above to ship settings, and set `"checkUpdates": false` when updates are rolled out centrally.
