import { i18n, type Locale } from "$lib/i18n/index.svelte";

export type ThemePref = "dark" | "light" | "system";
export type Mode = "simple" | "advanced";

interface Persisted {
  theme: ThemePref;
  locale: Locale;
  mode: Mode;
  closeToTray: boolean;
}

const KEY = "grafit.settings.v1";

function load(): Partial<Persisted> {
  try {
    const raw = localStorage.getItem(KEY);
    return raw ? (JSON.parse(raw) as Partial<Persisted>) : {};
  } catch {
    return {};
  }
}

class Settings {
  theme = $state<ThemePref>("dark");
  mode = $state<Mode>("simple");
  closeToTray = $state(true);

  #media: MediaQueryList | null = null;

  init() {
    const saved = load();
    this.theme = saved.theme ?? "dark";
    this.mode = saved.mode ?? "simple";
    this.closeToTray = saved.closeToTray ?? true;
    if (saved.locale) i18n.set(saved.locale);
    else i18n.set(i18n.locale);

    this.#media = window.matchMedia("(prefers-color-scheme: light)");
    this.#media.addEventListener("change", () => this.applyTheme(false));
    this.applyTheme(false);
  }

  get resolvedTheme(): "dark" | "light" {
    if (this.theme !== "system") return this.theme;
    return this.#media?.matches ? "light" : "dark";
  }

  setTheme(theme: ThemePref) {
    this.theme = theme;
    this.applyTheme(true);
    this.save();
  }

  toggleTheme() {
    this.setTheme(this.resolvedTheme === "dark" ? "light" : "dark");
  }

  setLocale(locale: Locale) {
    i18n.set(locale);
    this.save();
  }

  setMode(mode: Mode) {
    this.mode = mode;
    this.save();
  }

  setCloseToTray(value: boolean) {
    this.closeToTray = value;
    this.save();
  }

  private applyTheme(animate: boolean) {
    const root = document.documentElement;
    if (animate) {
      root.classList.add("theme-transition");
      window.setTimeout(() => root.classList.remove("theme-transition"), 360);
    }
    root.dataset.theme = this.resolvedTheme;
  }

  private save() {
    const data: Persisted = {
      theme: this.theme,
      locale: i18n.locale,
      mode: this.mode,
      closeToTray: this.closeToTray,
    };
    try {
      localStorage.setItem(KEY, JSON.stringify(data));
    } catch {
      /* storage can be unavailable; settings then live for this session only */
    }
  }
}

export const settings = new Settings();
