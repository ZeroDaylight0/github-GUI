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
  safeOps: boolean;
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
  /** Background fetch interval in minutes, 0 turns it off. */
  autoFetchMinutes: number;
  proxy: string;
  /** git's proxy sign-in: "" (git picks), basic, ntlm, negotiate. */
  proxyAuth: string;
  caFile: string;
  offline: boolean;
  checkUpdates: boolean;
  ticketUrl: string;
  highContrast: boolean;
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
  safeOps = $state(true);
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
  autoFetchMinutes = $state(15);
  proxy = $state("");
  proxyAuth = $state("");
  caFile = $state("");
  offline = $state(false);
  checkUpdates = $state(true);
  /** Link for ticket numbers such as SHOP-142: "https://jira.example.com/browse/{id}". */
  ticketUrl = $state("");
  highContrast = $state(false);
  /** Settings fixed by the organization's policy file; the UI shows them as read-only. */
  locked = $state<string[]>([]);
  appearance = $state<Appearance>({ ...defaultAppearance });

  #media: MediaQueryList | null = null;

  init() {
    const saved = load();
    this.theme = saved.theme ?? "dark";
    this.mode = saved.mode ?? "simple";
    this.closeToTray = saved.closeToTray ?? true;
    this.showHints = saved.showHints ?? true;
    this.confirmDangerous = saved.confirmDangerous ?? true;
    this.safeOps = saved.safeOps ?? true;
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
    this.autoFetchMinutes = saved.autoFetchMinutes ?? 15;
    this.proxy = saved.proxy ?? "";
    this.proxyAuth = saved.proxyAuth ?? "";
    this.caFile = saved.caFile ?? "";
    this.offline = saved.offline ?? false;
    this.checkUpdates = saved.checkUpdates ?? true;
    this.ticketUrl = saved.ticketUrl ?? "";
    this.highContrast = saved.highContrast ?? false;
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
    if (this.locked.includes(key)) return;
    (this as unknown as Record<string, unknown>)[key] = value;
    this.save();
    if (key === "highContrast") this.applyTheme(true);
  }

  /** Values from the administrator's policy file win over the user's and cannot be changed. */
  applyPolicy(policy: Record<string, unknown> | null) {
    if (!policy) return;
    const allowed = ["offline", "proxy", "proxyAuth", "caFile", "checkUpdates", "defaultBranch", "fetchOnOpen", "autoFetchMinutes", "ticketUrl", "confirmDangerous", "safeOps"];
    const locked: string[] = [];
    const self = this as unknown as Record<string, unknown>;
    for (const key of allowed) {
      if (key in policy) {
        // Remember the user's own value: it is what gets saved, so it comes back if the
        // administrator later removes the rule.
        if (!(key in this.#own)) this.#own[key] = self[key];
        self[key] = policy[key];
        locked.push(key);
      }
    }
    this.locked = locked;
  }

  /** The user's values for settings the policy file currently overrides. */
  #own: Record<string, unknown> = {};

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
    if (data.theme === "dark" || data.theme === "light" || data.theme === "system") this.theme = data.theme;
    this.setAppearance({ ...defaultAppearance, ...data.appearance });
  }

  private applyTheme(animate: boolean) {
    const root = document.documentElement;
    if (animate) {
      root.classList.add("theme-transition");
      window.setTimeout(() => root.classList.remove("theme-transition"), 360);
    }
    root.dataset.theme = this.resolvedTheme;
    root.classList.toggle("hc", this.highContrast);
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
      safeOps: this.safeOps,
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
      autoFetchMinutes: this.autoFetchMinutes,
      proxy: this.proxy,
      proxyAuth: this.proxyAuth,
      caFile: this.caFile,
      offline: this.offline,
      checkUpdates: this.checkUpdates,
      ticketUrl: this.ticketUrl,
      highContrast: this.highContrast,
      appearance,
    };
    // Policy values are not the user's choice: never write them into the user's settings.
    for (const [key, value] of Object.entries(this.#own)) (data as unknown as Record<string, unknown>)[key] = value;
    try {
      localStorage.setItem(KEY, JSON.stringify(data));
    } catch {
      /* storage can be unavailable; settings then live for this session only */
    }
  }
}

export const settings = new Settings();
