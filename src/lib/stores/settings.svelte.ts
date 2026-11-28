import { i18n, type Locale } from "$lib/i18n/index.svelte";
import { applyAppearance, defaultAppearance, type Appearance } from "$lib/theme/appearance";

export type ThemePref = "dark" | "light" | "system";
export type Mode = "simple" | "advanced";
export type CommitMode = "single" | "split";
export type NotifySound = "off" | "soft" | "chime" | "custom";
export type PullPref = "ffOnly" | "merge" | "rebase";

export const defaultTemplates = ["init", "feat", "fix", "docs", "refactor", "style", "test", "chore"];

interface Persisted {
  theme: ThemePref;
  locale: Locale;
  mode: Mode;
  closeToTray: boolean;
  showHints: boolean;
  confirmDangerous: boolean;
  defaultBranch: string;
  autoRefresh: boolean;
  showUnchanged: boolean;
  commitMode: CommitMode;
  templates: string[];
  notifySound: NotifySound;
  notifyVolume: number;
  toastSeconds: number;
  pullMode: PullPref;
  githubClientId: string;
  fetchOnOpen: boolean;
  appearance: Omit<Appearance, "backgroundImage">;
}

const KEY = "grafit.settings.v1";
// Kept apart from the rest so a large picture never blocks saving the other settings.
const IMAGE_KEY = "grafit.background.v1";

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
  showHints = $state(true);
  confirmDangerous = $state(true);
  defaultBranch = $state("main");
  autoRefresh = $state(true);
  showUnchanged = $state(true);
  commitMode = $state<CommitMode>("single");
  templates = $state<string[]>([...defaultTemplates]);
  notifySound = $state<NotifySound>("soft");
  notifyVolume = $state(0.4);
  toastSeconds = $state(5);
  pullMode = $state<PullPref>("ffOnly");
  /** OAuth app client ID for browser sign-in; empty uses the one built into Grafit. */
  githubClientId = $state("");
  fetchOnOpen = $state(true);
  appearance = $state<Appearance>({ ...defaultAppearance });

  #media: MediaQueryList | null = null;

  init() {
    const saved = load();
    this.theme = saved.theme ?? "dark";
    this.mode = saved.mode ?? "simple";
    this.closeToTray = saved.closeToTray ?? true;
    this.showHints = saved.showHints ?? true;
    this.confirmDangerous = saved.confirmDangerous ?? true;
    this.defaultBranch = saved.defaultBranch ?? "main";
    this.autoRefresh = saved.autoRefresh ?? true;
    this.showUnchanged = saved.showUnchanged ?? true;
    this.commitMode = saved.commitMode ?? "single";
    this.templates = saved.templates?.length ? saved.templates : [...defaultTemplates];
    this.notifySound = saved.notifySound ?? "soft";
    this.notifyVolume = saved.notifyVolume ?? 0.4;
    this.toastSeconds = saved.toastSeconds ?? 5;
    this.pullMode = saved.pullMode ?? "ffOnly";
    this.githubClientId = saved.githubClientId ?? "";
    this.fetchOnOpen = saved.fetchOnOpen ?? true;
    let image: string | null = null;
    try {
      image = localStorage.getItem(IMAGE_KEY);
    } catch {
      /* ignore */
    }
    this.appearance = { ...defaultAppearance, ...saved.appearance, backgroundImage: image };
    i18n.set(saved.locale ?? i18n.locale);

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

  /** Generic setter for simple preferences. */
  update<K extends keyof Omit<Persisted, "appearance" | "theme" | "locale">>(key: K, value: Persisted[K]) {
    (this as unknown as Record<string, unknown>)[key] = value;
    this.save();
  }

  setCloseToTray(value: boolean) {
    this.update("closeToTray", value);
  }

  setAppearance(patch: Partial<Appearance>) {
    this.appearance = { ...this.appearance, ...patch };
    if ("backgroundImage" in patch) {
      try {
        if (patch.backgroundImage) localStorage.setItem(IMAGE_KEY, patch.backgroundImage);
        else localStorage.removeItem(IMAGE_KEY);
      } catch {
        /* too large for storage: it still applies for this session */
      }
    }
    this.applyTheme(false);
    this.save();
  }

  resetAppearance() {
    this.setAppearance({ ...defaultAppearance });
  }

  exportTheme(): string {
    return JSON.stringify({ grafitTheme: 1, theme: this.theme, appearance: this.appearance }, null, 2);
  }

  importTheme(json: string) {
    const data = JSON.parse(json) as { grafitTheme?: number; theme?: ThemePref; appearance?: Partial<Appearance> };
    if (data.grafitTheme !== 1 || !data.appearance) throw new Error("Not a Grafit theme file");
    if (data.theme) this.theme = data.theme;
    this.setAppearance({ ...defaultAppearance, ...data.appearance });
  }

  private applyTheme(animate: boolean) {
    const root = document.documentElement;
    if (animate) {
      root.classList.add("theme-transition");
      window.setTimeout(() => root.classList.remove("theme-transition"), 360);
    }
    root.dataset.theme = this.resolvedTheme;
    applyAppearance(this.appearance, this.resolvedTheme);
  }

  private save() {
    const { backgroundImage: _image, ...appearance } = this.appearance;
    const data: Persisted = {
      theme: this.theme,
      locale: i18n.locale,
      mode: this.mode,
      closeToTray: this.closeToTray,
      showHints: this.showHints,
      confirmDangerous: this.confirmDangerous,
      defaultBranch: this.defaultBranch,
      autoRefresh: this.autoRefresh,
      showUnchanged: this.showUnchanged,
      commitMode: this.commitMode,
      templates: this.templates,
      notifySound: this.notifySound,
      notifyVolume: this.notifyVolume,
      toastSeconds: this.toastSeconds,
      pullMode: this.pullMode,
      githubClientId: this.githubClientId,
      fetchOnOpen: this.fetchOnOpen,
      appearance,
    };
    try {
      localStorage.setItem(KEY, JSON.stringify(data));
    } catch {
      /* storage can be unavailable; settings then live for this session only */
    }
  }
}

export const settings = new Settings();
