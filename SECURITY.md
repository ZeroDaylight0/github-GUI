# Security

## Reporting a vulnerability

Please do not open a public issue. Use GitHub's private reporting instead: **Security → Report a vulnerability** on this repository. You will get an answer within a few days.

## How Grafit handles secrets

- **Tokens** are stored only in the operating system's credential store: Windows Credential Manager, Secret Service (GNOME Keyring, KWallet) on Linux, Keychain on macOS. Grafit's own files contain only the account login, server and provider.
- **Browser sign-in** uses the OAuth authorization code flow with PKCE and a one-time redirect to `127.0.0.1`. Your password never passes through Grafit.
- **Git authentication** passes the token to git as an environment variable that sets an HTTP header for that one server. It never appears in command arguments, the process list, the command log or git's config files.
- **Nothing is sent** anywhere except to the Git servers you use. There is no telemetry. The optional update check asks GitHub for the latest version number only. Offline mode turns off all network access.
- **Diagnostics files** contain versions and settings only, without tokens, paths, names or code.
- **Safety nets**: files that look like secrets (`.env`, private keys) are never ticked automatically for a commit.

## Supported versions

Security fixes go into the latest release.
