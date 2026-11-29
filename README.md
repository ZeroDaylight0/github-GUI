<div align="center">

<img src="src-tauri/icons/128x128@2x.png" width="96" alt="Grafit logo">

# Grafit

**A fast desktop client for Git, GitHub, GitLab and Gitea on Windows, macOS and Linux**

Simple mode for everyday work. Advanced mode for branches, pull requests, CI, rebase and everything else.

[![Release](https://img.shields.io/github/v/release/ZeroDaylight0/github-GUI?color=7b4cf5&label=release)](https://github.com/ZeroDaylight0/github-GUI/releases/latest)
[![CI](https://github.com/ZeroDaylight0/github-GUI/actions/workflows/ci.yml/badge.svg)](https://github.com/ZeroDaylight0/github-GUI/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-2fb67c)](LICENSE)

[Download](https://github.com/ZeroDaylight0/github-GUI/releases/latest) · [Try it in the browser](https://zerodaylight0.github.io/github-GUI/) · [Roadmap](ROADMAP.md) · [Русский](#русский)

![Grafit demo: open a project, drag files into separate commits, switch on Liquid Glass and backgrounds](docs/demo.gif)

</div>

## Performance at a glance

<!-- bench:start -->
Idle at the start screen, measured on 28 November 2026 on a GitHub-hosted runner (Windows Server 2022, AMD EPYC, 16 GB RAM). All three apps ran on the same machine, one after another, three runs each, median shown. [Workflow run and raw data](https://github.com/ZeroDaylight0/github-GUI/actions/runs/46131937883).

| App | Private memory | RAM (working set) | CPU at idle | Processes | Window created after |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Grafit 0.3.0** | **102 MB** | **300 MB** | 0% | 7 | **0.26 s** |
| GitHub Desktop 3.7.1 | 187 MB | 305 MB | 0% | 4 | 0.76 s |
| GitKraken 12.7.0 | 1019 MB | 1304 MB | 2% | 9 | 1.30 s |

Private memory is what each app uses for itself: Grafit needs about half of GitHub Desktop and a tenth of GitKraken. The working set also counts shared system libraries, which is why it is higher for every app; for Grafit it includes the WebView2 runtime that Windows shares between apps. CPU is the average share of one core. The Windows portable executable is 8.4 MB.
<!-- bench:end -->

How it is measured: [`bench/measure.ps1`](bench/measure.ps1) starts each app fresh, waits 25 seconds, then samples it once a second for 30 seconds. Memory is summed over the whole process tree (WebView2 or Electron helpers included). CPU is the average share of one core over the sampling window. Each app runs three times and the median is reported. Anyone can repeat it with the [Benchmark workflow](.github/workflows/bench.yml).

## Features

### Everyday work

- **Pick exactly what to commit.** The whole project tree with search, filters and sorting. Tick files or folders, open the diff of any file, discard a whole file or just one part of it.
- **Separate commits, the easy way.** Tick files, write a message, add the commit to the queue, then drag more files onto any queued commit with the mouse. Make all commits at once, or one commit for everything. Undo the last commit in one click.
- **Sign in like in VS Code.** "Sign in with GitHub" opens the normal GitHub page in your browser (password, passkey, Google or SSO) and comes back by itself. Tokens work too, for GitHub, GitHub Enterprise, GitLab and Gitea/Forgejo. Tokens live only in the system keychain.
- **Sync.** Fetch, pull (fast-forward only, merge or rebase) and push with ahead and behind counters that stay fresh thanks to a quiet background fetch. Publish a new repository to your account or organization in one dialog, with a README, a `.gitignore` for your language and a license if you want them. Clone straight from your account.
- **Commit messages that carry more.** Quick type chips (`feat`, `fix`, …), ticket numbers from the branch name, co-authors picked from the history, and your `commit.template` from git config filled in for you.
- **Safety nets.** Files such as `.env` and private keys are never ticked automatically, large files are flagged for Git LFS, destructive actions ask first, and every git command Grafit runs is shown in a live log.

### Power tools

- **Line-level control.** Stage, unstage or discard a single hunk or just the lines you pick, commit only what is staged, amend the last commit.
- **Conflicts without leaving the app.** A banner shows a merge, rebase or cherry-pick that stopped; a three-way resolver shows yours, the common ancestor and the incoming version side by side with a live result.
- **History you can rewrite.** Interactive rebase with drag and drop (keep, rename, squash, fixup, drop), cherry-pick, revert, reset, branch or tag from any commit, reflog with one-click restore.
- **Know your code.** File history across renames and line-by-line blame.
- **Tabs and groups.** Keep several repositories open as tabs (Ctrl+Tab, Ctrl+W, drag to reorder), save them as groups and fetch or pull a whole group at once.
- **Big repositories.** Files and history scroll virtually, git output streams with live progress, and clones can be partial, shallow, sparse or single-branch. A "Large repository" card turns on FSMonitor, untracked cache, commit-graph and background maintenance and picks sparse folders. Measured on the Linux kernel, Chromium and nixpkgs: [results](docs/benchmarks/large-repos.md).
- **Command-line companion.** One switch makes Grafit git's `difftool` and `mergetool`.
- **Repository tools.** Worktrees, submodules, Git LFS patterns and file locking, commit signing (SSH, GPG, S/MIME), hooks on and off, patches in and out, SSH keys (also on a FIDO2 hardware key) with upload to your account, open in VS Code, JetBrains IDEs, Cursor, Zed or a terminal, and a git console for anything else.

### Hosting and code review

- **Pull requests and merge requests** on GitHub, GitHub Enterprise, GitLab, Gitea and Forgejo, Bitbucket Data Center and Azure DevOps: lists with filters and labels, create from the current branch, read the changed files, comment on a single line, approve or request changes, merge (merge, squash or rebase).
- **Issues, CI and releases.** GitHub Actions, GitLab pipelines, Azure Pipelines and Jenkins builds with their logs inside the app, releases with download counts, local tags you can push.
- **Ticket links.** Numbers like `SHOP-142` from the branch name go into the commit message with one click and become links to Jira, Linear or YouTrack.

### Make it yours

- **Liquid Glass.** Frosted, translucent panels that blur a background behind them.
- **Backgrounds.** Eight built-in gradient backgrounds that stay sharp at any size, or your own picture, with a readability control so text is always clear.
- **Everything else.** Accent, warning and background colors, corner radius, scale, fonts, density, animations, dark, light and high-contrast themes, theme export and import, rebindable shortcuts, a command palette (Ctrl+K), notification sounds (soft, chime or your own), English and Russian.

### Assistant

- **Chat beside your code.** A panel on the right (Ctrl+L) streams answers from the model you choose. It can see the current changes and recent history when you allow it, and can write the commit message for you.
- **Any provider.** OpenAI, Anthropic, Gemini, OpenRouter, Mistral, Groq, DeepSeek, xAI, local Ollama or LM Studio, or any OpenAI-compatible server. Pick one and the address fills in; models load from the provider into a list that refreshes by itself. The key stays in the system keychain and is only sent over HTTPS or to your own computer.

### For companies

- Proxy (HTTP, HTTPS, SOCKS5, NTLM and Kerberos sign-in for git), a company root certificate and an offline mode for git and the API.
- A per-machine MSI for silent roll-out, plus winget and Chocolatey manifests.
- A central policy file that sets and locks settings ([details](ARCHITECTURE.md#enterprise-configuration)).
- No telemetry. A diagnostics file for bug reports that contains no tokens, paths, names or code.
- A software bill of materials (CycloneDX) with every release.

| Liquid Glass | Pull request review |
| :---: | :---: |
| ![Liquid Glass](docs/screenshots/glass.png) | ![Pull requests](docs/screenshots/pull-requests.png) |
| **History and commit menu** | **Repository tools** |
| ![History](docs/screenshots/history.png) | ![Repository tools](docs/screenshots/tools.png) |
| **Start screen** | **Light theme** |
| ![Start screen](docs/screenshots/start-screen.png) | ![Light theme](docs/screenshots/light.png) |

## Download

Get the latest version from [Releases](https://github.com/ZeroDaylight0/github-GUI/releases/latest).

| System | Installer | Without installation |
| --- | --- | --- |
| Windows 10/11, 64-bit | [`grafit-v0.4.0-windows-x64-setup.exe`](https://github.com/ZeroDaylight0/github-GUI/releases/download/v0.4.0/grafit-v0.4.0-windows-x64-setup.exe) | [`grafit-v0.4.0-windows-x64-portable.exe`](https://github.com/ZeroDaylight0/github-GUI/releases/download/v0.4.0/grafit-v0.4.0-windows-x64-portable.exe) |
| Windows 10/11, 32-bit (x86) | [`grafit-v0.4.0-windows-x86-setup.exe`](https://github.com/ZeroDaylight0/github-GUI/releases/download/v0.4.0/grafit-v0.4.0-windows-x86-setup.exe) | [`grafit-v0.4.0-windows-x86-portable.exe`](https://github.com/ZeroDaylight0/github-GUI/releases/download/v0.4.0/grafit-v0.4.0-windows-x86-portable.exe) |
| macOS 11+, Intel and Apple Silicon | [`grafit-v0.4.0-macos-universal.dmg`](https://github.com/ZeroDaylight0/github-GUI/releases/download/v0.4.0/grafit-v0.4.0-macos-universal.dmg) | — |
| Linux, any distribution | — | [`grafit-v0.4.0-linux-x86_64.AppImage`](https://github.com/ZeroDaylight0/github-GUI/releases/download/v0.4.0/grafit-v0.4.0-linux-x86_64.AppImage) |
| Debian, Ubuntu, Mint | [`grafit-v0.4.0-linux-amd64.deb`](https://github.com/ZeroDaylight0/github-GUI/releases/download/v0.4.0/grafit-v0.4.0-linux-amd64.deb) | — |
| Fedora, RHEL, openSUSE | [`grafit-v0.4.0-linux-x86_64.rpm`](https://github.com/ZeroDaylight0/github-GUI/releases/download/v0.4.0/grafit-v0.4.0-linux-x86_64.rpm) | — |

With [Scoop](https://scoop.sh) on Windows:

```powershell
scoop install https://raw.githubusercontent.com/ZeroDaylight0/github-GUI/main/packaging/scoop/grafit.json
```

winget and Chocolatey manifests for each release are in [packaging](packaging) and attached to the release as `package-manifests.zip`; they are not in the public catalogues yet. From a clone:

```powershell
winget install --manifest packaging\winget\0.3.0      # needs: winget settings --enable LocalManifestFiles
cd packaging\chocolatey; choco pack; choco install grafit -s .
```

Companies can roll out the per-machine MSI silently (`msiexec /i grafit-…-windows-x64.msi /qn`), see [silent installation](ARCHITECTURE.md#silent-installation).

The portable `.exe` runs without installation. Grafit uses the system Git; on Windows without Git, the start screen installs a portable copy just for Grafit, and elsewhere get it from [git-scm.com](https://git-scm.com/downloads).

Builds are not code-signed yet ([plan](docs/SIGNING.md)). On Windows, if SmartScreen appears, click **More info → Run anyway**; on macOS, right-click the app and choose **Open** the first time. Every release has [SHA-256 checksums](https://github.com/ZeroDaylight0/github-GUI/releases/download/v0.4.0/grafit-v0.4.0-SHA256SUMS.txt) and a software bill of materials.

## Live demo

[zerodaylight0.github.io/github-GUI](https://zerodaylight0.github.io/github-GUI/) runs the real interface in the browser with sample data. Nothing is saved or sent anywhere.

## Building

You need [Node.js](https://nodejs.org) 20+, [Rust](https://rustup.rs) and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS.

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
- Отдельные коммиты через очередь, файлы можно перетаскивать мышкой в нужный коммит. Отмена последнего коммита одной кнопкой.
- Вход через GitHub в браузере, как в VS Code, или по токену; GitHub Enterprise, GitLab и Gitea. Токены только в системном хранилище.
- Fetch, pull и push, fetch в фоне, публикация репозитория с README, .gitignore и лицензией, клонирование из своего аккаунта.
- Соавторы коммита, номер задачи из названия ветки, шаблон сообщения из настроек git.
- Добавление в коммит отдельных кусков и даже отдельных строк, 3-way разрешение конфликтов, интерактивный rebase перетаскиванием, reflog, blame и история файла.
- Worktree, подмодули, Git LFS с блокировкой файлов, подпись коммитов, хуки, патчи, SSH-ключи (в том числе на аппаратном ключе FIDO2), консоль git.
- Вкладки с репозиториями и группы: fetch или pull всей группы разом.
- Большие репозитории: виртуальная прокрутка, потоковый вывод git, частичное, неглубокое и разреженное клонирование, настройки для монорепозиториев. Проверено на ядре Linux, Chromium и nixpkgs.
- Pull request на GitHub, GitLab, Gitea, Bitbucket Data Center и Azure DevOps: файлы, комментарии к строкам, одобрение и слияние прямо в программе. Задачи, релизы, CI с логами, включая Jenkins.
- Grafit как difftool и mergetool для git в командной строке.
- Чат с моделью справа (Ctrl+L): OpenAI, Anthropic, Gemini, OpenRouter, Ollama и любые совместимые с OpenAI серверы, список моделей подгружается сам, ключ в системном хранилище.
- Liquid Glass, восемь встроенных фонов или своя картинка, темы, цвета, шрифты, палитра команд, звуки уведомлений.
- Для компаний: прокси (в том числе NTLM и Kerberos для git), корпоративный сертификат, офлайн-режим, политика администратора, MSI для тихой установки, winget и Chocolatey, без телеметрии.

Скачать: [Releases](https://github.com/ZeroDaylight0/github-GUI/releases/latest). Для 64-битной Windows нужен файл `x64`, для 32-битной — `x86` (это то же, что «x32»). Попробовать в браузере: [демо](https://zerodaylight0.github.io/github-GUI/). План развития — в [ROADMAP.md](ROADMAP.md).
