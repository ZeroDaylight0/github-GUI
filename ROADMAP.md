# Roadmap

Grafit aims to suit solo developers and large companies alike. Status: ✅ done, 🔨 in progress, ⬜ planned.

## Stage 1. Foundation (done)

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

## Stage 2. Accounts and sync

- 🔨 GitHub sign-in in the browser (OAuth device flow) and with a token, multiple accounts
- ⬜ Tokens stored only in the OS keychain: Windows Credential Manager, libsecret / KWallet
- ⬜ Push, pull, fetch; create repositories (name, visibility, description, README, .gitignore, license, organization)
- ⬜ SSH: generate an ed25519 key and upload it, hardware keys (FIDO2 `sk-` keys)
- ⬜ Bundled portable Git or an install button when Git is missing

## Stage 3. Advanced Git

- ⬜ Line and hunk staging, unstage, discard
- ⬜ Three-way conflict editor (Ours, Base, Theirs and Result)
- ⬜ Interactive rebase with drag and drop (pick, reword, edit, squash, fixup, drop)
- ⬜ Stash actions, amend, reset, revert, cherry-pick, tags
- ⬜ Reflog and recovery of lost commits and branches
- ⬜ Blame and file history across renames (`log --follow`)
- ⬜ Worktrees, submodules, subtree
- ⬜ Full Git LFS: tracking by pattern, pull and fetch, lock and unlock
- ⬜ Commit and tag signing (GPG, SSH, S/MIME)
- ⬜ Hooks with live output and the right `PATH`
- ⬜ Create and apply patches (`format-patch`, `apply`, `am`)
- ⬜ Built-in terminal

## Stage 4. Hosting and code review

- ⬜ GitHub Enterprise Server, GitLab (cloud and self-managed), Gitea and Forgejo, Bitbucket Data Center, Azure DevOps Server
- ⬜ Pull and merge requests: lists, review, line comments, suggestions, approvals
- ⬜ Issues, releases with uploads, repository settings
- ⬜ CI status (GitHub Actions, GitLab CI, Jenkins) on commits and pull requests, with logs
- ⬜ Ticket numbers from branch names (Jira, Linear, YouTrack) in commit messages, clickable links
- ⬜ Open a file at a line in VS Code, JetBrains IDEs or Neovim; Grafit as an external diff and merge tool

## Stage 5. Scale and performance

- ⬜ Virtual scrolling for files, history and diffs (tens of thousands of rows)
- ⬜ Streaming git output in Rust instead of reading it whole
- ⬜ Partial clone, sparse checkout, FSMonitor and commit-graph for monorepos
- ⬜ Tabs and workspaces: repository groups, pull a whole group at once
- ⬜ Published speed and memory benchmarks

## Stage 6. Enterprise readiness

- ⬜ System HTTP/HTTPS/SOCKS5 proxies, including NTLM and Kerberos
- ⬜ Corporate root certificates (custom root CA)
- ⬜ SSO and OAuth with custom client IDs for self-hosted instances
- ⬜ Offline mode: no hidden requests; updates and avatars can be switched off
- ⬜ Central admin configuration (`/etc/grafit/config.json`, Windows registry)
- ⬜ Silent install (`msiexec /qn`), Winget, Chocolatey, Scoop, Flatpak, Snap, deb, rpm, AUR
- ⬜ Signed executables for Windows SmartScreen
- ⬜ Diagnostic archive for bug reports without private data
- ⬜ Accessibility: full keyboard control, command palette, screen readers, high-contrast theme (WCAG, Section 508)

## Stage 7. Notifications and updates

- ⬜ Custom rounded notifications with sounds (off, Windows sounds, your own files)
- ⬜ Opt-in auto-update

## Quality and trust

- ⬜ CI: Windows and Linux builds, tests, `cargo audit`, `npm audit`
- ⬜ SBOM listing every library and its license
- ⬜ End-to-end tests on real repositories
- ⬜ `CONTRIBUTING.md`, `SECURITY.md`, architecture overview
- ⬜ Translation-friendly locale files for community translations
