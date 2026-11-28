import { mix, readableOn } from "./color";
import { presetCss } from "./backgrounds";

export type Motion = "full" | "reduced" | "off";
export type Density = "comfortable" | "compact";
export type FontChoice = "onest" | "system";
export type MonoChoice = "jetbrains" | "system";

export interface Appearance {
  /** null keeps the theme's own colour. */
  accent: string | null;
  danger: string | null;
  background: string | null;
  backgroundImage: string | null;
  /** Built-in background (see backgrounds.ts); used when no own picture is set. */
  backgroundPreset: string | null;
  /** Liquid Glass: frosted, translucent panels with soft highlights. */
  glass: boolean;
  /** Tint over the background that keeps text readable, 0..0.85. */
  scrim: number;
  /** How strongly the image shows through, 0..1. */
  imageOpacity: number;
  imageBlur: number;
  /** Panel opacity when a background image is set, 0.4..1. */
  panelOpacity: number;
  radius: number;
  scale: number;
  font: FontChoice;
  mono: MonoChoice;
  fontSize: number;
  motion: Motion;
  density: Density;
}

export const defaultAppearance: Appearance = {
  accent: null,
  danger: null,
  background: null,
  backgroundImage: null,
  backgroundPreset: null,
  glass: false,
  scrim: 0.35,
  imageOpacity: 1,
  imageBlur: 0,
  panelOpacity: 0.86,
  radius: 1,
  scale: 1,
  font: "onest",
  mono: "jetbrains",
  fontSize: 13,
  motion: "full",
  density: "comfortable",
};

export const accentPresets = [
  { name: "violet", color: "#7b4cf5" },
  { name: "crimson", color: "#e5394b" },
  { name: "orchid", color: "#c13cc9" },
  { name: "indigo", color: "#5b5bf5" },
  { name: "ocean", color: "#2491d6" },
  { name: "emerald", color: "#2fb67c" },
  { name: "amber", color: "#e59c2f" },
  { name: "graphite", color: "#8e8aa0" },
];

export const backgroundPresets = {
  dark: ["#0b0910", "#000000", "#0d0f14", "#120a0d", "#0a0f0c", "#14111f"],
  light: ["#f5f3f9", "#ffffff", "#f4f5f7", "#fbf5f5", "#f3f7f4", "#f7f4ee"],
};

const OVERRIDES = [
  "--accent",
  "--accent-hover",
  "--accent-text",
  "--accent-soft",
  "--accent-soft-line",
  "--on-accent",
  "--selected",
  "--danger",
  "--danger-text",
  "--danger-soft",
  "--bg",
  "--bg-sunken",
  "--surface",
  "--surface-2",
  "--surface-hover",
  "--line",
  "--line-strong",
  "--line-focus",
  "--scrollbar",
  "--font-sans",
  "--font-mono",
  "--radius-xs",
  "--radius-sm",
  "--radius-md",
  "--radius-lg",
  "--radius-xl",
  "--dur-fast",
  "--dur-med",
  "--dur-slow",
  "--row-h",
  "--bg-image",
  "--bg-image-opacity",
  "--bg-image-blur",
  "--bg-scrim",
  "--glass-blur",
  "--ui-zoom",
];

/** Writes the user's appearance as CSS variable overrides on top of the theme tokens. */
export function applyAppearance(a: Appearance, theme: "dark" | "light") {
  const root = document.documentElement;
  const s = root.style;
  for (const v of OVERRIDES) s.removeProperty(v);
  const dark = theme === "dark";
  const css = getComputedStyle(root);
  const token = (name: string) => css.getPropertyValue(name).trim();

  // Background first: everything else is mixed against it.
  const bg = a.background ?? token("--bg");
  if (a.background) {
    const toward = dark ? "#ffffff" : "#000000";
    s.setProperty("--bg", bg);
    s.setProperty("--bg-sunken", dark ? mix(bg, "#000000", 0.25) : mix(bg, "#000000", 0.025));
    s.setProperty("--surface", dark ? mix(bg, toward, 0.035) : mix(bg, "#ffffff", 0.75));
    s.setProperty("--surface-2", dark ? mix(bg, toward, 0.06) : mix(bg, "#ffffff", 0.45));
    s.setProperty("--surface-hover", dark ? mix(bg, toward, 0.09) : mix(bg, "#000000", 0.035));
    s.setProperty("--line", mix(bg, toward, dark ? 0.08 : 0.08));
    s.setProperty("--line-strong", mix(bg, toward, dark ? 0.13 : 0.12));
    s.setProperty("--line-focus", mix(bg, toward, dark ? 0.25 : 0.25));
    s.setProperty("--scrollbar", mix(bg, toward, 0.15));
  }

  if (a.accent) {
    const acc = a.accent;
    s.setProperty("--accent", acc);
    s.setProperty("--accent-hover", mix(acc, dark ? "#ffffff" : "#000000", 0.12));
    s.setProperty("--accent-text", dark ? mix(acc, "#ffffff", 0.35) : mix(acc, "#000000", 0.12));
    s.setProperty("--accent-soft", mix(bg, acc, dark ? 0.25 : 0.14));
    s.setProperty("--accent-soft-line", mix(bg, acc, dark ? 0.4 : 0.3));
    s.setProperty("--selected", mix(bg, acc, dark ? 0.14 : 0.1));
    s.setProperty("--on-accent", readableOn(acc));
  } else if (a.background) {
    const acc = token("--accent");
    s.setProperty("--accent-soft", mix(bg, acc, dark ? 0.25 : 0.14));
    s.setProperty("--selected", mix(bg, acc, dark ? 0.14 : 0.1));
  }

  if (a.danger) {
    s.setProperty("--danger", a.danger);
    s.setProperty("--danger-text", dark ? mix(a.danger, "#ffffff", 0.35) : mix(a.danger, "#000000", 0.15));
    s.setProperty("--danger-soft", mix(bg, a.danger, dark ? 0.12 : 0.1));
  }

  const art = a.backgroundImage ? `url("${a.backgroundImage}")` : presetCss(a.backgroundPreset, theme);
  if (art || a.glass) {
    // Panels become translucent so the background shows through. Liquid Glass goes further
    // and lets every panel blur what is behind it; without a background it uses the theme art.
    const alpha = a.glass ? Math.min(a.panelOpacity, dark ? 0.55 : 0.6) : a.panelOpacity;
    for (const name of ["--surface", "--surface-2", "--bg-sunken", "--surface-hover"]) {
      const value = s.getPropertyValue(name) || token(name);
      s.setProperty(name, `color-mix(in srgb, ${value} ${Math.round(alpha * 100)}%, transparent)`);
    }
    s.setProperty("--bg-image", art ?? presetCss("aurora", theme)!);
    s.setProperty("--bg-image-opacity", String(a.imageOpacity));
    s.setProperty("--bg-image-blur", `${a.imageBlur}px`);
    s.setProperty("--bg-scrim", String(a.scrim));
    s.setProperty("--glass-blur", a.glass ? "22px" : "0px");
  }
  root.classList.toggle("glass", a.glass);
  root.classList.toggle("has-art", !!art || a.glass);

  if (a.font === "system") s.setProperty("--font-sans", 'system-ui, "Segoe UI", "Ubuntu", sans-serif');
  if (a.mono === "system") s.setProperty("--font-mono", 'ui-monospace, "Cascadia Code", "Consolas", monospace');

  if (a.radius !== 1) {
    const base = { xs: 5, sm: 7, md: 9, lg: 12, xl: 16 };
    for (const [k, v] of Object.entries(base)) s.setProperty(`--radius-${k}`, `${Math.round(v * a.radius)}px`);
  }

  if (a.motion !== "full") {
    const f = a.motion === "off" ? 0 : 0.5;
    s.setProperty("--dur-fast", `${Math.round(120 * f)}ms`);
    s.setProperty("--dur-med", `${Math.round(200 * f)}ms`);
    s.setProperty("--dur-slow", `${Math.round(320 * f)}ms`);
  }
  root.dataset.motion = a.motion;

  s.setProperty("--row-h", a.density === "compact" ? "26px" : "32px");
  root.style.fontSize = `${a.fontSize}px`;
  document.body.style.fontSize = `${a.fontSize}px`;
  s.setProperty("--ui-zoom", String(a.scale));
}
