<div align="center">

# Grafit

**A fast desktop client for Git and GitHub on Windows and Linux**

Simple mode for everyday work. Advanced mode when you need branches, history and everything else.

[Roadmap](ROADMAP.md) · [Русский](#русский)

![Separate commits in Grafit](docs/screenshots/separate-commits.png)

</div>

## Features

- **Pick exactly what to commit.** The whole project tree with search, filters and sorting. Tick files or entire folders; everything else stays untouched.
- **Separate commits, the easy way.** Tick a few files, write a message, add the commit to the queue, repeat, then make all commits at once. Or put everything into one commit.
- **Safety nets.** Files such as `.env` and private keys are never ticked automatically, and large files are flagged for Git LFS.
- **Advanced mode.** Icon rail, branch panel with stashes, commit history with a branch graph and diff viewer, branch management, and a live log of every git command Grafit runs.
- **Uses your Git.** Grafit runs the Git you already have installed, with all your config, keys and hooks.
- **Make it yours.** Accent, warning and background colors, a background image with blur, corner radius, scale, fonts, animations, list density, theme export and import, and rebindable keyboard shortcuts.
- **Native feel.** Custom title bar, tray icon, dark and light themes, English and Russian UI, live refresh when files change.

| History and diff | Light theme |
| :---: | :---: |
| ![History](docs/screenshots/history.png) | ![Light theme](docs/screenshots/simple-light.png) |
| **Appearance settings** | |
| ![Appearance](docs/screenshots/appearance.png) | |

Coming next: GitHub sign-in, push and pull, GitLab and Gitea, line staging, a conflict editor, interactive rebase and code review. See the [roadmap](ROADMAP.md).

## Building

You need [Node.js](https://nodejs.org) 20+, [Rust](https://rustup.rs) and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS.

```sh
npm install
npm run tauri dev     # run in development
npm run tauri build   # build the installer and executable
```

`npm run dev` opens the interface in a regular browser with demo data, without Rust and without a real repository.

## License

[MIT](LICENSE)

---

## Русский

Grafit — быстрый клиент Git и GitHub для Windows и Linux. Простой режим для повседневной работы и продвинутый, когда нужны ветки, история и всё остальное.

- Дерево всего проекта с поиском, фильтрами и сортировкой. Отмечаете нужные файлы и папки.
- Отдельные коммиты: отметили файлы, написали сообщение, добавили в очередь, повторили, затем сделали все коммиты разом. Или один коммит на всё.
- Защита от отправки секретов (`.env`, ключи) и предупреждение о больших файлах для Git LFS.
- Продвинутый режим: панель иконок, ветки и stash, история с графом и просмотром изменений, журнал всех git-команд.
- Используется установленный Git со всеми настройками, ключами и хуками.
- Полная настройка внешнего вида и горячих клавиш, тёмная и светлая темы, русский и английский интерфейс.

Сборка: `npm install`, затем `npm run tauri build`. План развития — в [ROADMAP.md](ROADMAP.md).
