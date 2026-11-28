# Grafit

Fast desktop client for Git and GitHub for Windows and Linux. A simple mode for everyday work, and an advanced mode when you need branches, history and the rest.

**Русский** · [English](#english)

## Возможности

Готово:

- Выбор папки или перетаскивание её в окно, инициализация Git одной кнопкой
- Дерево изменённых файлов с поиском, фильтрами и сортировкой
- Один коммит на всё или отдельные коммиты: по файлам, по папкам или группами, которые собираются перетаскиванием
- Защита от случайной отправки секретов (`.env`, ключи) и предупреждение о больших файлах (Git LFS)
- Автообновление статуса при изменениях в папке
- Тёмная и светлая темы, русский и английский интерфейс, своя шапка окна, сворачивание в трей

В работе: вход в GitHub (через браузер и токеном), создание репозиториев, push и pull, ветки, история с графом, pull request, релизы, GitLab и Gitea, собственные уведомления со звуками, полная настройка внешнего вида.

## Сборка

Нужны [Node.js](https://nodejs.org) 20+, [Rust](https://rustup.rs) и зависимости Tauri для вашей ОС ([инструкция](https://v2.tauri.app/start/prerequisites/)).

```sh
npm install
npm run tauri dev     # запуск для разработки
npm run tauri build   # установщик и исполняемый файл
```

---

## English

Grafit is a fast desktop Git and GitHub client for Windows 10+ and Linux, built with Tauri, Rust and Svelte.

Done so far: open or drop a folder, initialize Git, browse changed files with search, filters and sorting, commit everything at once or split changes into separate commits (per file, per folder or custom groups), guard against committing secrets, flag large files for Git LFS, live refresh on file changes, dark and light themes, Russian and English UI, custom title bar and tray.

Coming next: GitHub sign-in (browser and token), repository creation, push and pull, branches, history graph, pull requests, releases, GitLab and Gitea, custom notifications with sounds, full appearance customization.

Build with `npm install` and `npm run tauri build` (needs Node.js 20+, Rust and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)).

## License

[MIT](LICENSE)
