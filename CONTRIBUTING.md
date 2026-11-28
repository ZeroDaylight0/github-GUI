# Contributing to Grafit

Thanks for helping. Bug reports, translations, ideas and pull requests are all welcome.

## Reporting a bug

Open an issue with:

- what you did, what you expected and what happened;
- your OS and Grafit version (Settings → About);
- a diagnostics file if you can: Settings → About → Save diagnostics. It contains versions and settings only, never tokens, paths, names or code.

Security problems go to [SECURITY.md](SECURITY.md) instead of a public issue.

## Development setup

You need [Node.js](https://nodejs.org) 20+, [Rust](https://rustup.rs) and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS.

```sh
npm install
npm run tauri dev       # desktop app with hot reload
npm run dev             # interface only, in a browser, with demo data
```

Before sending a pull request:

```sh
npm run check           # Svelte and TypeScript
npx playwright test     # end-to-end tests of the interface (demo data)
cd src-tauri
cargo fmt
cargo test              # Rust tests against real temporary repositories
```

CI runs the same checks on Windows and Linux.

## Where things live

See [ARCHITECTURE.md](ARCHITECTURE.md). In short: Rust in `src-tauri/src` runs git and talks to hosting APIs; Svelte in `src/` draws the interface; `src/lib/mock.ts` is the demo backend used in the browser.

## Guidelines

- Every git operation goes through `src-tauri/src/git/runner.rs`, so it appears in the command log. Secrets are passed as environment variables, never as arguments.
- Every color comes from the design tokens in `src/lib/styles/tokens.css`. No hard-coded colors in components, so themes and customization keep working.
- Animate only `transform` and `opacity`.
- All UI text goes into both `src/lib/i18n/*.ru.ts` and `*.en.ts`. Keep it short and plain.
- New backend features come with a Rust test that uses a real temporary repository.
- Commits follow [Conventional Commits](https://www.conventionalcommits.org): `feat(scope): …`, `fix(scope): …`.

## Translations

UI texts are in `src/lib/i18n/`. Copy `en.ts` and `hub.en.ts`, translate the values (not the keys) and add the language to `src/lib/i18n/index.svelte.ts`.
