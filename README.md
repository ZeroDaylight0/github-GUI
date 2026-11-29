<div align="center">

<img src="src-tauri/icons/128x128@2x.png" width="96" alt="Grafit logo">

# Grafit

**A fast desktop client for Git, GitHub, GitLab and Gitea on Windows, macOS and Linux**

Simple mode for everyday work. Advanced mode for branches, pull requests, CI, rebase and everything else.

[![Release](https://img.shields.io/github/v/release/ZeroDaylight0/github-GUI?color=7b4cf5&label=release&style=flat-square)](https://github.com/ZeroDaylight0/github-GUI/releases/latest)
[![CI](https://img.shields.io/github/actions/workflow/status/ZeroDaylight0/github-GUI/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/ZeroDaylight0/github-GUI/actions/workflows/ci.yml)
[![Platforms](https://img.shields.io/badge/Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-1b1528?style=flat-square)](#download)
[![License: MIT](https://img.shields.io/badge/license-MIT-2fb67c?style=flat-square)](LICENSE)

### [⬇ Download](#download) · [▶ Try it in the browser](https://zerodaylight0.github.io/github-GUI/) · [Roadmap](ROADMAP.md) · [Русский](#русский)

![Grafit demo: drag files into separate commits, switch on Liquid Glass, see what a reset would lose and run Git Doctor](docs/demo.gif)

</div>

<table>
<tr>
<td width="33%" valign="top">

### Hard to lose work
Before a reset, rebase or branch deletion Grafit shows what is at stake and saves a recovery point, uncommitted files included.

</td>
<td width="33%" valign="top">

### Light and quick
Rust and the system web view instead of a bundled browser. About half the private memory of GitHub Desktop.

</td>
<td width="33%" valign="top">

### Real Git, no lock-in
Your own Git, config, hooks and keys. Every command Grafit runs is shown in a live log.

</td>
</tr>
</table>

## Performance at a glance

<!-- bench:start -->
Idle at the start screen, measured on 29 November 2026 on a GitHub-hosted runner (Windows Server 2022, AMD EPYC, 16 GB RAM). All three apps ran on the same machine, one after another, three runs each, median shown. [Workflow run and raw data](https://github.com/ZeroDaylight0/github-GUI/actions/runs/46254482326).

| App | Private memory | RAM (working set) | CPU at idle | Processes | Window created after |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Grafit 1.0.0** | **104 MB** | **306 MB** | 0% | 7 | **0.27 s** |
| GitHub Desktop 3.7.1 | 197 MB | 310 MB | 0% | 4 | 0.76 s |
| GitKraken 12.7.0 | 1014 MB | 1309 MB | 2% | 9 | 1.53 s |

Private memory is what each app uses for itself: Grafit needs about half of GitHub Desktop and a tenth of GitKraken. The working set also counts shared system libraries, which is why it is higher for every app; for Grafit it includes the WebView2 runtime that Windows shares between apps. CPU is the average share of one core. The Windows portable executable is 9.2 MB.
<!-- bench:end -->

How it is measured: [`bench/measure.ps1`](bench/measure.ps1) starts each app fresh, waits 25 seconds, then samples it once a second for 30 seconds. Memory is summed over the whole process tree (WebView2 or Electron helpers included). CPU is the average share of one core over the sampling window. Each app runs three times and the median is reported. Anyone can repeat it with the [Benchmark workflow](.github/workflows/bench.yml).

## Features

### Everyday work

- **Pick exactly what to commit.** The whole project tree with search, filters and sorting. Tick files or folders, open the diff of any file, discard a whole file or just one part of it.
- **Separate commits, the easy way.** Tick files, write a message, add the commit to the queue, then drag more files onto any queued commit with the mouse. Make all commits at once, or one commit for everything. Undo the last commit in one click.
- **Sign in like in VS Code.** "Sign in with GitHub" opens the normal GitHub page in your browser (password, passkey, Google or SSO) and comes back by itself. Tokens work too, for GitHub, GitHub Enterprise, GitLab and Gitea/Forgejo. Tokens live only in the system keychain.
- **Sync.** Fetch, pull (fast-forward only, merge or rebase) and push with ahead and behind counters that stay fresh thanks to a quiet background fetch. Publish a new repository to your account or organization in one dialog, with a README, a `.gitignore` for your language and a license if you want them.
- **Commit messages that carry more.** Quick type chips (`feat`, `fix`, …), ticket numbers from the branch name, co-authors picked from the history, and your `commit.template` filled in for you.

### Work safely

- **See it before it happens.** Reset, rebase, merge, pull, checkout, force push and branch deletion show which commits would be lost, which uncommitted files are at risk and where conflicts will be.
- **Recovery points.** The branch, the staged state and every uncommitted file are saved first, and can be restored in one click. A restore can itself be undone.
- **Git Doctor.** Checks identity, SSH, sign-in, remotes, tokens left in URLs, large files, LFS, unfinished operations, stale locks, hooks and conflicting settings. Every fix shows its commands before running them.
- **Bisect wizard.** Find the commit that broke something by answering "works" or "broken", or let a test command answer, with a picture of the commits still suspected.
- **Safety nets.** Files such as `.env` and private keys are never ticked automatically, and large files are flagged for Git LFS.

### Agent workspaces

- **One worktree per task.** Start your command-line coding agent in it, while your own checkout stays untouched.
- **Follow, compare, take back.** See its changes and commits, take whole files, single hunks or commits, run the tests there, and remove the workspace when done. Its work stays recoverable.

### Reading changes

- Changed words inside changed lines, syntax colors, moved blocks marked as moved, and a mode that ignores whitespace.
- Pictures and SVG side by side or with a swipe, JSON compared by value, CSV by cell.
- Very long diffs render only the lines in view.

### Power tools

- **Line-level control.** Stage, unstage or discard a single hunk or just the lines you pick, amend the last commit.
- **Conflicts without leaving the app.** A banner shows a merge, rebase or cherry-pick that stopped; a three-way resolver shows yours, the common ancestor and the incoming version with a live result.
- **History you can rewrite.** Interactive rebase with drag and drop, cherry-pick, revert, reset, branch or tag from any commit, reflog with one-click restore, file history and blame.
- **Tabs and groups.** Keep several repositories open as tabs and fetch or pull a whole group at once.
- **Big repositories.** Virtual scrolling, streaming git output, partial, shallow and sparse clones, FSMonitor and commit-graph. Measured on the Linux kernel, Chromium and nixpkgs: [results](docs/benchmarks/large-repos.md).
- **Repository tools.** Worktrees, submodules, Git LFS and file locking, commit signing (SSH, GPG, S/MIME), hooks, patches, SSH keys (also FIDO2), "open in" your editor, a git console, and Grafit as git's `difftool` and `mergetool`.

### Hosting and code review

- **Pull and merge requests** on GitHub, GitHub Enterprise, GitLab, Gitea, Forgejo, Bitbucket Data Center and Azure DevOps: create, read files, comment on a line, approve or request changes, merge.
- **Issues, CI and releases.** GitHub Actions, GitLab pipelines, Azure Pipelines and Jenkins with logs inside the app.

### Make it yours

- **Liquid Glass** and eight built-in backgrounds, or your own picture with a readability control.
- Accent and background colors, corner radius, scale, fonts, density, animations, dark, light and high-contrast themes, theme export, rebindable shortcuts, a command palette (Ctrl+K), notification sounds, English and Russian.

### Assistant

A panel on the right (Ctrl+L) streams answers from the model you choose, can see the current changes when you allow it and writes the commit message. Works with hosted providers, local Ollama or LM Studio and any OpenAI-compatible server. The key stays in the system keychain.

### For companies

- Proxy (HTTP, HTTPS, SOCKS5, NTLM and Kerberos for git), a company root certificate and an offline mode.
- A per-machine MSI for silent roll-out and a central policy file that sets and locks settings ([details](ARCHITECTURE.md#enterprise-configuration)).
- No telemetry, a diagnostics file without tokens, paths or code, and a CycloneDX SBOM with every release.

## Screenshots

| See what is at stake | Git Doctor |
| :---: | :---: |
| ![Safety dialog](docs/screenshots/safety.png) | ![Git Doctor](docs/screenshots/doctor.png) |
| **Agent workspaces** | **Bisect wizard** |
| ![Agent workspaces](docs/screenshots/workspaces.png) | ![Bisect wizard](docs/screenshots/bisect.png) |
| **History and diff** | **Pull request review** |
| ![History](docs/screenshots/history.png) | ![Pull requests](docs/screenshots/pull-requests.png) |
| **Separate commits** | **Liquid Glass** |
| ![Changes](docs/screenshots/changes.png) | ![Liquid Glass](docs/screenshots/glass.png) |
| **Start screen** | **Light theme** |
| ![Start screen](docs/screenshots/start-screen.png) | ![Light theme](docs/screenshots/light.png) |

## Download

Get the latest version from [Releases](https://github.com/ZeroDaylight0/github-GUI/releases/latest).

| System | Installer | Without installation |
| --- | --- | --- |
| Windows 10/11, 64-bit | [`grafit-v1.0.1-windows-x64-setup.exe`](https://github.com/ZeroDaylight0/github-GUI/releases/download/v1.0.1/grafit-v1.0.1-windows-x64-setup.exe) | [`grafit-v1.0.1-windows-x64-portable.exe`](https://github.com/ZeroDaylight0/github-GUI/releases/download/v1.0.1/grafit-v1.0.1-windows-x64-portable.exe) |
| Windows 10/11, 32-bit (x86) | [`grafit-v1.0.1-windows-x86-setup.exe`](https://github.com/ZeroDaylight0/github-GUI/releases/download/v1.0.1/grafit-v1.0.1-windows-x86-setup.exe) | [`grafit-v1.0.1-windows-x86-portable.exe`](https://github.com/ZeroDaylight0/github-GUI/releases/download/v1.0.1/grafit-v1.0.1-windows-x86-portable.exe) |
| macOS 11+, Intel and Apple Silicon | [`grafit-v1.0.1-macos-universal.dmg`](https://github.com/ZeroDaylight0/github-GUI/releases/download/v1.0.1/grafit-v1.0.1-macos-universal.dmg) | — |
| Linux, any distribution | — | [`grafit-v1.0.1-linux-x86_64.AppImage`](https://github.com/ZeroDaylight0/github-GUI/releases/download/v1.0.1/grafit-v1.0.1-linux-x86_64.AppImage) |
| Debian, Ubuntu, Mint | [`grafit-v1.0.1-linux-amd64.deb`](https://github.com/ZeroDaylight0/github-GUI/releases/download/v1.0.1/grafit-v1.0.1-linux-amd64.deb) | — |
| Fedora, RHEL, openSUSE | [`grafit-v1.0.1-linux-x86_64.rpm`](https://github.com/ZeroDaylight0/github-GUI/releases/download/v1.0.1/grafit-v1.0.1-linux-x86_64.rpm) | — |

With [Scoop](https://scoop.sh) on Windows:

```powershell
scoop install https://raw.githubusercontent.com/ZeroDaylight0/github-GUI/main/packaging/scoop/grafit.json
```

Each release also attaches `package-manifests.zip` with winget, Chocolatey and AUR files; they are not in the public catalogues yet. Flatpak and Snap packages are built from the release in CI ([workflow](.github/workflows/packages.yml), files in [packaging](packaging)). Companies can roll out the per-machine MSI silently with `msiexec /i … /qn`, see [silent installation](ARCHITECTURE.md#silent-installation).

The portable `.exe` runs without installation. Grafit uses the system Git; on Windows without Git, the start screen installs a portable copy just for Grafit, and elsewhere get it from [git-scm.com](https://git-scm.com/downloads).

Builds are not code-signed yet ([plan](docs/SIGNING.md)). On Windows, if SmartScreen appears, click **More info → Run anyway**; on macOS, right-click the app and choose **Open** the first time. Every release has [SHA-256 checksums](https://github.com/ZeroDaylight0/github-GUI/releases/download/v1.0.1/grafit-v1.0.1-SHA256SUMS.txt) and a software bill of materials.

## Live demo

[zerodaylight0.github.io/github-GUI](https://zerodaylight0.github.io/github-GUI/) runs the real interface in the browser with sample data. Nothing is saved or sent anywhere.

## Building

You need [Node.js](https://nodejs.org) 22+, [Rust](https://rustup.rs) and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS.

```sh
npm install
npm run tauri dev     # run in development
npm run tauri build   # build the installer and executable
npx playwright test   # end-to-end tests of the interface
```

`npm run dev` opens the interface in a regular browser with demo data, without Rust and without a real repository. More in [CONTRIBUTING.md](CONTRIBUTING.md) and [ARCHITECTURE.md](ARCHITECTURE.md); security details in [SECURITY.md](SECURITY.md).

## License

[MIT](LICENSE)

---

## Русский

Grafit — быстрый клиент Git, GitHub, GitLab и Gitea для Windows, macOS и Linux. Простой режим для повседневной работы и продвинутый, когда нужны ветки, pull request, CI, rebase и всё остальное.

- Дерево всего проекта: отмечаете файлы и папки, смотрите изменения, отменяете файл целиком или только его часть.
- Отдельные коммиты через очередь, файлы можно перетаскивать мышкой в нужный коммит.
- Безопасные операции: перед reset, rebase, слиянием и удалением ветки видно, что пропадёт; сохраняется точка восстановления вместе с незакоммиченными файлами.
- Git Doctor находит типичные поломки и показывает команды исправления до запуска. Мастер bisect ищет коммит, после которого всё сломалось.
- Рабочие пространства агентов: отдельный worktree под задачу, запуск консольного помощника и тестов, перенос файлов, кусков и коммитов обратно.
- Просмотр изменений: подсветка слов и синтаксиса, перемещённые блоки, режим без пробелов, сравнение картинок, JSON и CSV.
- Вход через GitHub в браузере или по токену; GitHub Enterprise, GitLab, Gitea, Bitbucket Data Center и Azure DevOps. Токены только в системном хранилище.
- Pull request, задачи, релизы и CI с логами прямо в программе, включая Jenkins.
- Построчный стейджинг, 3-way разрешение конфликтов, интерактивный rebase, reflog, blame, вкладки и группы репозиториев, большие репозитории.
- Liquid Glass, фоны, темы, палитра команд, звуки уведомлений, чат с моделью на выбор.
- Для компаний: прокси, корпоративный сертификат, офлайн-режим, политика администратора, MSI для тихой установки, без телеметрии.

Скачать: [Releases](https://github.com/ZeroDaylight0/github-GUI/releases/latest). Для 64-битной Windows нужен файл `x64`, для 32-битной — `x86` (это то же, что «x32»). Попробовать в браузере: [демо](https://zerodaylight0.github.io/github-GUI/). План развития — в [ROADMAP.md](ROADMAP.md).
