# Roadmap

Grafit aims to suit solo developers and large companies alike. Status: ✅ done, 🔨 partly done, ⬜ planned.

## Stage 1. Foundation (done in 0.1)

- ✅ Custom title bar, tray, dark and light themes, English and Russian UI
- ✅ Uses the system Git with all its settings (`/etc/gitconfig`, `~/.gitconfig`, hooks, keys)
- ✅ Open or drop a folder, initialize Git, handle nested repositories
- ✅ Whole-project file tree with search, filters and sorting
- ✅ One commit for everything, or a queue of separate commits built from ticked files
- ✅ Secret detection and Git LFS warnings
- ✅ Folder watching, history with a branch graph and diff, branch management, stash list
- ✅ Diff size limit with a "show anyway" button
- ✅ Live log of every git command Grafit runs
- ✅ Clone any repository by URL
- ✅ Full appearance customization and rebindable shortcuts

## Stage 2. Accounts and sync (done in 0.2)

- ✅ GitHub sign-in in the browser (OAuth device flow) and with a token, multiple accounts, default account per server
- ✅ Tokens stored only in the OS keychain: Windows Credential Manager, Secret Service on Linux
- ✅ Account switcher in the title bar, accounts on the start screen, a Start screen button everywhere
- ✅ Fetch, pull (fast-forward only, merge, rebase) and push with token auth scoped to the remote host; publish a new branch
- ✅ Create a repository (name, visibility, description, organization) and push to it; connect an existing remote
- ✅ Clone from a list of your own repositories
- ⬜ README, `.gitignore` and license templates when creating a repository
- ⬜ SSH: generate an ed25519 key and upload it, hardware keys (FIDO2 `sk-` keys)
- 🔨 Missing Git: a download button today; a bundled portable Git is planned

## Stage 3. Advanced Git

- ✅ Diff of pending changes, discard per file, undo last commit
- ✅ Stash, restore, apply and delete; revert, cherry-pick, reset (soft, mixed, hard); tags (create, push, delete); branch or tag from any commit
- 🔨 Amend: supported in the core, button in the commit panel planned
- ⬜ Line and hunk staging
- ⬜ Three-way conflict editor (Ours, Base, Theirs and Result); today an operation in conflict can be aborted
- ⬜ Interactive rebase with drag and drop (pick, reword, edit, squash, fixup, drop)
- ⬜ Reflog and recovery of lost commits and branches
- ⬜ Blame and file history across renames (`log --follow`)
- ⬜ Worktrees, submodules, subtree
- ⬜ Full Git LFS: tracking by pattern, pull and fetch, lock and unlock
- ⬜ Commit and tag signing (GPG, SSH, S/MIME)
- ⬜ Hooks with live output and the right `PATH`
- ⬜ Create and apply patches (`format-patch`, `apply`, `am`)
- ⬜ Built-in terminal (the command log is there already)

## Stage 4. Hosting and code review

- ✅ Accounts for GitHub Enterprise Server, GitLab (cloud and self-managed), Gitea and Forgejo
- ✅ Pull requests on GitHub, GitHub Enterprise and Gitea: lists with filters and labels, create from the current branch (also as draft)
- ✅ Issues: lists with labels and comment counts
- ✅ Releases with download counts; GitHub Actions runs with status on every branch
- ⬜ Reviews in the app: line comments, suggestions, approvals
- ⬜ GitLab merge requests and issues, Bitbucket Data Center, Azure DevOps Server
- ⬜ CI from GitLab CI and Jenkins, logs inside the app
- ⬜ Ticket numbers from branch names (Jira, Linear, YouTrack) in commit messages, clickable links
- ⬜ Open a file at a line in VS Code, JetBrains IDEs or Neovim; Grafit as an external diff and merge tool

## Stage 5. Scale and performance

- ✅ Published speed and memory benchmarks with a reproducible workflow
- ⬜ Virtual scrolling for files, history and diffs (tens of thousands of rows)
- ⬜ Streaming git output in Rust instead of reading it whole
- ⬜ Partial clone, sparse checkout, FSMonitor and commit-graph for monorepos
- ⬜ Tabs and workspaces: repository groups, pull a whole group at once

## Stage 6. Enterprise readiness

- ✅ Custom OAuth client IDs for self-hosted GitHub Enterprise
- ✅ Builds for Windows x64 and x86, Linux AppImage and deb
- 🔨 Offline mode: no telemetry and no avatar requests today; an explicit offline switch is planned
- ⬜ System HTTP/HTTPS/SOCKS5 proxies, including NTLM and Kerberos
- ⬜ Corporate root certificates (custom root CA)
- ⬜ Central admin configuration (`/etc/grafit/config.json`, Windows registry)
- ⬜ Silent install (`msiexec /qn`), Winget, Chocolatey, Scoop, Flatpak, Snap, rpm, AUR
- ⬜ Signed executables for Windows SmartScreen
- ⬜ Diagnostic archive for bug reports without private data
- 🔨 Accessibility: command palette and keyboard shortcuts are done; screen reader pass and a high-contrast theme are planned

## Stage 7. Notifications and updates

- ✅ Custom rounded notifications with sounds (off, soft, chime, your own file), volume and duration
- ⬜ Opt-in auto-update

## Quality and trust

- ✅ CI: Windows and Linux builds, type checks, Rust tests, `cargo audit`, `npm audit`
- ✅ Web demo of the real interface on GitHub Pages
- ⬜ SBOM listing every library and its license
- ⬜ End-to-end tests on real repositories
- ⬜ `CONTRIBUTING.md`, `SECURITY.md`, architecture overview
- ⬜ Translation-friendly locale files for community translations
