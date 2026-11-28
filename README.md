<div align="center">

# Grafit

**Fast desktop client for Git and GitHub for Windows and Linux**

A simple mode for everyday work, and an advanced mode when you need branches, history and the rest.

**Русский** · [English](#english) · [План развития](ROADMAP.md)

![Grafit: выбор файлов и отдельные коммиты](docs/screenshots/split-commits.png)

</div>

## Возможности

- **Выбор файлов перед отправкой.** Всё дерево проекта с поиском, фильтрами и сортировкой. Отмечаете нужные файлы и папки, остальное остаётся как есть.
- **Отдельные коммиты.** Один коммит на всё или несколько: по файлам, по папкам или своими группами, которые собираются перетаскиванием.
- **Защита от ошибок.** Файлы вроде `.env` и ключей не отмечаются автоматически и подсвечиваются. Большие файлы помечаются для Git LFS.
- **Продвинутый режим.** История с графом веток и просмотром изменений, создание, переключение и удаление веток.
- **Работает с вашим Git.** Используется установленный Git со всеми настройками, ключами и хуками.
- **Настраивается всё.** Акцентный цвет, цвет фона, картинка на фоне с размытием, скругления, масштаб, шрифты, анимации, плотность списков, экспорт и импорт тем.
- **Горячие клавиши.** Любое действие можно переназначить.
- **Своё окно.** Тёмная и светлая темы, русский и английский интерфейс, сворачивание в трей, слежение за папкой, подсказки по шагам в простом режиме.

| Простой режим, светлая тема | История и изменения |
| :---: | :---: |
| ![Простой режим](docs/screenshots/simple-light.png) | ![История](docs/screenshots/history-dark.png) |
| **Стартовый экран** | **Свои цвета, фон и шрифты** |
| ![Стартовый экран](docs/screenshots/welcome-light.png) | ![Внешний вид](docs/screenshots/settings-dark.png) |
| **Горячие клавиши** | **Отдельные коммиты** |
| ![Горячие клавиши](docs/screenshots/hotkeys-dark.png) | ![Отдельные коммиты](docs/screenshots/split-commits.png) |

Дальше: вход в GitHub, push и pull, GitLab и Gitea, построчный стейджинг, редактор конфликтов, интерактивный rebase, код-ревью, корпоративные прокси и сертификаты. Полный список в [ROADMAP.md](ROADMAP.md).

## Сборка

Нужны [Node.js](https://nodejs.org) 20+, [Rust](https://rustup.rs) и зависимости Tauri для вашей ОС ([инструкция](https://v2.tauri.app/start/prerequisites/)).

```sh
npm install
npm run tauri dev     # запуск для разработки
npm run tauri build   # установщик и исполняемый файл
```

`npm run dev` открывает интерфейс в браузере с демонстрационными данными, без Rust и без настоящего репозитория.

---

## English

Grafit is a fast desktop Git and GitHub client for Windows 10+ and Linux, built with Tauri, Rust and Svelte.

- Browse the whole project tree with search, filters and sorting, and tick exactly what to push
- Commit everything at once or split changes into separate commits per file, per folder or custom drag-and-drop groups
- Secrets such as `.env` and private keys are never ticked by default; large files are flagged for Git LFS
- Advanced mode: history with a branch graph and diff viewer, branch management
- Uses your installed Git with all its config, keys and hooks
- Custom window, dark and light themes, Russian and English UI, tray, live refresh on file changes

See the [roadmap](ROADMAP.md) for what comes next. Build with `npm install` and `npm run tauri build` (needs Node.js 20+, Rust and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)).

## License

[MIT](LICENSE)
