# Security

## Reporting a vulnerability

Please do not open a public issue. Use GitHub's private reporting instead: **Security → Report a vulnerability** on this repository. You will get an answer within a few days.

## How Grafit handles secrets

- **Tokens** are stored only in the operating system's credential store: Windows Credential Manager, Secret Service (GNOME Keyring, KWallet) on Linux, Keychain on macOS. Grafit's own files contain only the account login, server and provider.
- **Browser sign-in** uses the OAuth authorization code flow with PKCE and a one-time redirect to `127.0.0.1`. Your password never passes through Grafit.
- **Git authentication** goes through Grafit's own credential helper. For each git command Grafit registers a one-off grant on a loopback port; git's environment carries only a random ticket, never the token. The grant answers only the command's server, only a few times (once for a plain fetch or push, which git spends before any hook starts), and it is revoked when the command ends. `pull` is split into a fetch with credentials and a merge or rebase without them, so `post-merge`, `post-checkout` and `post-rewrite` hooks get nothing. The token never appears in command arguments, environment variables, the process list, the command log or git's config files. A test runs a hostile `pre-push` hook that dumps its environment and asks git for a password, and checks that it gets neither.
- **Content Security Policy** in the desktop window: scripts only from the app itself (inline bootstrap scripts by hash), no plugins, frames or form posts, network access only to the app's IPC and the update check. An end-to-end test loads the production build under the same policy and fails on any violation. API calls to hosting services and AI providers are made by the Rust side, never by the web view.
- **AI assistant** keys live in the same credential store and are read only by the Rust side, which makes every request to the provider. A cloud provider's address is fixed in the app, so the web view cannot redirect a stored key elsewhere; for local and custom servers a key is sent only over `https://` or to `localhost`. Nothing goes to the provider until you write a message, and repository context (branch, changed file names, the diff you have open) is included only while "Share repository context" is on.
- **Nothing is sent** anywhere except to the Git servers you use and, if you set it up, the AI provider you chose. There is no telemetry. The optional update check asks GitHub for the latest version number only. Offline mode turns off all network access.
- **Diagnostics files** contain versions and settings only, without tokens, paths, names or code.
- **Safety nets**: files that look like secrets (`.env`, private keys) are never ticked automatically for a commit.

## Supported versions

Security fixes go into the latest release.
