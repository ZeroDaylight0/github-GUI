# Roadmap

Grafit aims to suit solo developers and large companies alike. Status: ✅ done, 🔨 partly done, ⬜ planned.

## Stage 1. Foundation (0.1)

- ✅ Custom title bar, tray, dark and light themes, English and Russian UI
- ✅ Uses the system Git with all its settings (`/etc/gitconfig`, `~/.gitconfig`, hooks, keys)
- ✅ Open or drop a folder, initialize Git, handle nested repositories
- ✅ Whole-project file tree with search, filters and sorting
- ✅ One commit for everything, or a queue of separate commits built from ticked files
- ✅ Secret detection and Git LFS warnings
- ✅ Folder watching, history with a branch graph and diff, branch management
- ✅ Live log of every git command Grafit runs
- ✅ Clone any repository by URL
- ✅ Full appearance customization and rebindable shortcuts

## Stage 2. Accounts and sync (0.2–0.3)

- ✅ "Sign in with GitHub" in the system browser (OAuth code flow with PKCE), like VS Code
- ✅ Tokens for GitHub, GitHub Enterprise, GitLab, Gitea and Forgejo; several accounts, one default per server
- ✅ Tokens only in the OS keychain: Windows Credential Manager, Secret Service, macOS Keychain
- ✅ Account switcher in the title bar, accounts on the start screen, a Start screen button everywhere
- ✅ Fetch, pull (fast-forward only, merge, rebase) and push; publish a new branch
- ✅ Create a repository (name, visibility, description, organization) and push to it; connect an existing remote; clone from your account
- ✅ SSH: generate an ed25519 key and add it to the account
- ✅ README, `.gitignore` (ten languages and engines) and license (MIT, Apache 2.0, GPL 3.0, BSD, MPL, Unlicense) when publishing or later from the repository tools
- ✅ SSH keys on hardware security keys (FIDO2 `ed25519-sk`)
- ✅ Background fetch every 5, 15 or 60 minutes, paused offline and when minimized
- ✅ Missing Git: on Windows a one-click portable Git (MinGit, checked against its published SHA-256); a download link elsewhere

## Stage 3. Advanced Git (0.3)

- ✅ Hunk staging: stage, unstage and discard single parts of a file; commit only staged parts
- ✅ Amend, undo last commit, revert, cherry-pick, reset (soft, mixed, hard)
- ✅ Merge and rebase between branches; banner to continue or abort an operation
- ✅ Three-way conflict resolver: yours, the common ancestor, incoming, live result
- ✅ Interactive rebase with drag and drop (keep, rename, squash, fixup, drop)
- ✅ Reflog with one-click restore of lost commits
- ✅ File history across renames and line-by-line blame
- ✅ Stash: save, restore, apply, delete
- ✅ Tags: create, push, delete
- ✅ Worktrees and submodules
- ✅ Git LFS: track and untrack patterns, download files
- ✅ Commit and tag signing (SSH, GPG, S/MIME), per repository
- ✅ Hooks: list, turn on and off; their output in the command log
- ✅ Patches: save a commit as a patch, apply patch files (`format-patch`, `am`, `apply`)
- ✅ Git console with history (any git command)
- ✅ Single-line staging: pick lines inside a hunk to stage, unstage or discard
- ✅ Git LFS file locking: list, lock, unlock, force unlock
- ✅ Co-authors (`Co-authored-by`) picked from the history, `commit.template` from git config

## Stage 4. Hosting and code review (0.3)

- ✅ GitHub, GitHub Enterprise Server, GitLab (cloud and self-managed), Gitea and Forgejo
- ✅ Pull and merge requests: lists, create, changed files, line comments, approve, request changes, merge (merge, squash, rebase)
- ✅ Issues with labels and comment counts
- ✅ CI status: GitHub Actions runs, GitLab pipelines, Azure Pipelines and Jenkins builds
- ✅ Releases with download counts
- ✅ Ticket numbers from branch names in commit messages, clickable links (Jira, Linear, YouTrack)
- ✅ Open the project in VS Code, JetBrains IDEs, Cursor, Zed or a terminal
- 🔨 Bitbucket Data Center and Azure DevOps Server: pull requests, reviews, merge, issues (Azure work items) and pipelines; covered by recorded API responses, not yet by a live server in CI
- ✅ CI logs inside the app (GitHub, GitLab, Azure, Jenkins; long logs keep their last 2 MB), Jenkins jobs including multibranch
- ✅ Grafit as git's `difftool` and `mergetool` (one switch in Settings → Git; `trustExitCode` tells git whether the merge was saved)

## Stage 5. Scale and performance

- ✅ Published memory and CPU benchmarks against GitHub Desktop and GitKraken, with a reproducible workflow
- ✅ Virtual scrolling for files, history and very long diffs (tested with 300 000 files and 100 000 commits, and on the Linux kernel, Chromium and nixpkgs: [results](docs/benchmarks/large-repos.md))
- ✅ Streaming git output in Rust instead of reading it whole, with live progress for clone, fetch, pull and push
- ✅ Partial clone, shallow clone, sparse checkout, FSMonitor, untracked cache, commit-graph and background maintenance for monorepos
- ✅ Tabs and workspaces: open repositories as tabs (Ctrl+Tab, Ctrl+W, drag to reorder), repository groups, fetch or pull a whole group at once

## Stage 6. Enterprise readiness (0.3)

- ✅ Proxy (HTTP, HTTPS, SOCKS5) for git and the API
- ✅ Company root certificate (custom root CA)
- ✅ Offline mode: no network access at all
- ✅ Central admin policy file (`%ProgramData%\Grafit\policy.json`, `/etc/grafit/policy.json`) that sets and locks settings
- ✅ Custom OAuth client IDs for GitHub Enterprise
- ✅ Builds for Windows x64 and x86, macOS (universal), Linux AppImage and deb
- ✅ Diagnostics file for bug reports without private data
- ✅ Accessibility: command palette, keyboard shortcuts, high-contrast theme
- ⬜ Signed executables for Windows SmartScreen and macOS Gatekeeper ([plan](docs/SIGNING.md))
- 🔨 NTLM and Kerberos proxy authentication for git, signing in as the current user; hosting API calls still need an open or basic-auth proxy
- 🔨 Package managers: Scoop, plus winget, Chocolatey, AUR, Flatpak and Snap files generated for every release (not yet in the public catalogues); rpm and deb packages in releases; Flatpak and Snap are built and start-checked in CI
- ✅ Silent per-machine MSI install (`msiexec /i … /qn`) next to the per-user setup (`/S`)
- 🔨 Screen readers: automated WCAG 2.1 AA checks (axe-core) on every main screen in CI, keyboard tabs pattern; a manual NVDA and VoiceOver pass is still to do

## Stage 6½. Assistant (0.4)

- ✅ Settings → AI: OpenAI, Anthropic, Gemini, OpenRouter, Mistral, Groq, DeepSeek, xAI, Ollama, LM Studio or any OpenAI-compatible server; the address fills in by itself, models come from the provider in a list that refreshes, the key stays in the OS keychain
- ✅ Chat panel on the right (Ctrl+L) with streamed answers; it can see the current changes and recent history, and write the commit message

## Stage 7. Notifications, appearance and updates (0.3)

- ✅ Rounded notifications with sounds (off, soft, chime, your own file), volume and duration
- ✅ Liquid Glass mode, built-in backgrounds, your own picture with a readability control
- ✅ Update check on start-up (version number only, can be turned off or locked by policy)
- ⬜ Automatic background updates

## Quality and trust

- ✅ CI: Windows, Linux and macOS builds, type checks, Clippy with warnings as errors, Rust tests on real repositories, `cargo audit`, `npm audit`
- ✅ End-to-end tests of the interface in Chromium
- ✅ SBOM (CycloneDX) for npm and Rust dependencies in every release
- ✅ Web demo of the real interface on GitHub Pages
- ✅ `CONTRIBUTING.md`, `SECURITY.md`, `ARCHITECTURE.md`
- ✅ Translation-friendly locale files
- 🔨 End-to-end tests against a real Gitea server over HTTPS in CI (sign-in, private clone and push through Grafit's credential helper, pull requests, review, merge); GitHub and GitLab still use recorded responses
- ✅ Weekly benchmarks on the Linux kernel, Chromium and nixpkgs, cloned on GitHub-hosted runners

## Stage 8. Working safely and faster (1.0)

- ✅ Safe operations: before reset, rebase, merge, pull, checkout, force push and branch deletion, show what changes and what could be lost, and keep a recovery point that includes uncommitted work
- ✅ Git Doctor: checks for Git, identity, SSH, sign-in, remotes, large files, LFS, unfinished operations, hooks and config conflicts, each with an explanation and a fix that shows what it runs first
- ✅ Agent workspaces: one git worktree per task, start a command-line coding agent in it, follow and compare the changes, take files, hunks or commits back, run tests, clean up
- ✅ Diff viewer: word-level changes, syntax highlighting, ignore whitespace, moved blocks, image, SVG, JSON and CSV comparison
- ✅ Bisect wizard: good, bad and skip with a visual history, or an automatic test command

## After 1.0

These need keys, certificates, accounts or people that the project does not have yet.

- ⬜ Code signing for Windows and macOS (needs a certificate, see [plan](docs/SIGNING.md))
- ⬜ Automatic background updates (needs an update signing key)
- ⬜ Publishing to the winget, Chocolatey, AUR, Flathub and Snap Store catalogues
- ⬜ Live-server tests for GitHub, GitLab, Bitbucket and Azure DevOps (Gitea has them)
- ⬜ Manual screen reader pass with NVDA and VoiceOver
- ⬜ NTLM and Kerberos for hosting API calls
