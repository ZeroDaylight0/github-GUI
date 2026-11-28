<div align="center">

# Grafit

**A fast desktop client for Git, GitHub, GitLab and Gitea on Windows and Linux**

Simple mode for everyday work. Advanced mode for branches, pull requests, CI and everything else.

[Download](https://github.com/ZeroDaylight0/github-GUI/releases/latest) · [Try it in the browser](https://zerodaylight0.github.io/github-GUI/) · [Roadmap](ROADMAP.md) · [Русский](#русский)

![Grafit demo](docs/demo.gif)

</div>

## Performance at a glance

<!-- bench:start -->
Idle at the start screen, measured on 28 November 2026 on a GitHub-hosted runner (Windows Server 2022, AMD EPYC, 16 GB RAM). All three apps ran on the same machine, one after another, three runs each, median shown. [Workflow run and raw data](https://github.com/ZeroDaylight0/github-GUI/actions/runs/46124008085).

| App | Private memory | RAM (working set) | CPU at idle | Processes | Window created after |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Grafit 0.2.0** | **100 MB** | **293 MB** | 0% | 7 | **0.25 s** |
| GitHub Desktop 3.7.1 | 192 MB | 307 MB | 0% | 4 | 0.53 s |
| GitKraken 12.7.0 | 1018 MB | 1300 MB | 1% | 9 | 1.02 s |

Private memory is what each app uses for itself. The working set also counts shared system libraries, which is why it is higher for every app, and for Grafit it includes the WebView2 runtime that Windows shares between apps. CPU is the average share of one core; all three apps are essentially idle at their start screen. Grafit's portable executable is 7.7 MB.
<!-- bench:end -->

How it is measured: [`bench/measure.ps1`](bench/measure.ps1) starts each app fresh, waits 25 seconds, then samples it once a second for 30 seconds. Memory is summed over the whole process tree (WebView2 or Electron helpers included). CPU is the average share of one core over the sampling window. Each app runs three times and the median is reported. Anyone can repeat it with the [Benchmark workflow](.github/workflows/bench.yml).

## Features

- **Pick exactly what to commit.** The whole project tree with search, filters and sorting. Tick files or entire folders, open the diff of any file, discard what you do not need.
- **Separate commits, the easy way.** Tick a few files, write a message, add the commit to the queue, repeat, then make all commits at once. Or put everything into one commit. Undo the last commit with one click.
- **GitHub, GitLab and Gitea accounts.** Sign in to GitHub in the browser (OAuth device flow) or with a token for GitHub, GitHub Enterprise, GitLab and Gitea/Forgejo. Several accounts, one default per server. Tokens are kept only in the system keychain.
- **Sync.** Fetch, pull (fast-forward only, merge or rebase) and push with ahead and behind counters. Publish a new repository to your account or organization in one dialog.
- **Pull requests, issues, CI and releases.** Lists with filters and labels, new pull requests from the current branch, GitHub Actions runs with their status, releases with downloads, local tags you can create, push and delete.
- **History you can act on.** Branch graph, diff viewer and a commit menu: cherry-pick, revert, reset, create a branch or tag at any commit, open it on the website.
- **Safety nets.** Files such as `.env` and private keys are never ticked automatically, large files are flagged for Git LFS, destructive actions ask first, and every git command Grafit runs is shown in a live log.
- **Fast to drive.** Command palette (Ctrl+K), rebindable shortcuts, hover hints on every button, stash from the side panel.
- **Make it yours.** Accent, warning and background colors, a background image with blur, corner radius, scale, fonts, animations, list density, theme export and import, notification sounds (soft, chime or your own file).
- **Native feel.** Custom title bar, tray icon, dark and light themes, English and Russian UI, live refresh when files change. Uses the Git you already have, with all your config, keys and hooks.

| Start screen | Pull requests |
| :---: | :---: |
| ![Start screen](docs/screenshots/start-screen.png) | ![Pull requests](docs/screenshots/pull-requests.png) |
| **History and commit menu** | **Light theme** |
| ![History](docs/screenshots/history.png) | ![Light theme](docs/screenshots/light.png) |

## Download

Get the latest version from [Releases](https://github.com/ZeroDaylight0/github-GUI/releases/latest).

| System | File |
| --- | --- |
| Windows 10/11, 64-bit | `grafit-vX.Y.Z-windows-x64-setup.exe` or `…-x64-portable.exe` |
| Windows 10/11, 32-bit (x86) | `grafit-vX.Y.Z-windows-x86-setup.exe` or `…-x86-portable.exe` |
| Linux, any distribution | `grafit-vX.Y.Z-linux-x86_64.AppImage` |
| Debian, Ubuntu, Mint | `grafit-vX.Y.Z-linux-amd64.deb` |

The portable `.exe` runs without installation. Windows needs the WebView2 runtime, which ships with Windows 10 and 11. Grafit uses the system Git: install it from [git-scm.com](https://git-scm.com/downloads) if you do not have it.

## Live demo

[zerodaylight0.github.io/github-GUI](https://zerodaylight0.github.io/github-GUI/) runs the real interface in the browser with sample data. Nothing is saved or sent anywhere.

## Building

You need [Node.js](https://nodejs.org) 20+, [Rust](https://rustup.rs) and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS.

```sh
npm install
npm run tauri dev     # run in development
npm run tauri build   # build the installer and executable
```

`npm run dev` opens the interface in a regular browser with demo data, without Rust and without a real repository.

Browser sign-in uses a GitHub OAuth app with device flow enabled. Set its client ID at build time with the `GRAFIT_GITHUB_CLIENT_ID` environment variable, or enter it in Settings → Accounts. Signing in with a token works without it.

## License

[MIT](LICENSE)

---

## Русский

Grafit — быстрый клиент Git, GitHub, GitLab и Gitea для Windows и Linux. Простой режим для повседневной работы и продвинутый, когда нужны ветки, pull request, CI и всё остальное.

- Дерево всего проекта: отмечаете нужные файлы и папки, смотрите изменения в любом файле, отменяете лишнее.
- Отдельные коммиты через очередь или один коммит на всё. Последний коммит можно отменить одной кнопкой.
- Аккаунты GitHub (вход через браузер или по токену), GitHub Enterprise, GitLab и Gitea. Токены хранятся только в системном хранилище.
- Fetch, pull и push, публикация нового репозитория в аккаунт или организацию.
- Pull request, задачи, запуски GitHub Actions, релизы и теги прямо в программе.
- История с графом веток и меню коммита: cherry-pick, revert, reset, ветка или тег от любого коммита.
- Палитра команд (Ctrl+K), горячие клавиши, подсказки, полная настройка внешнего вида и звуков уведомлений.

Скачать: [Releases](https://github.com/ZeroDaylight0/github-GUI/releases/latest). Для 64-битной Windows нужен файл `x64`, для 32-битной — `x86` (это то же, что «x32»). Попробовать в браузере: [демо](https://zerodaylight0.github.io/github-GUI/). План развития — в [ROADMAP.md](ROADMAP.md).
