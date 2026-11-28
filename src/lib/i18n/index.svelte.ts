import { en } from "./en";
import { ru, type Dictionary } from "./ru";

export type Locale = "ru" | "en";

const dictionaries: Record<Locale, Dictionary> = { ru, en };

export function detectLocale(): Locale {
  const lang = typeof navigator !== "undefined" ? navigator.language.toLowerCase() : "en";
  return lang.startsWith("ru") || lang.startsWith("uk") || lang.startsWith("be") ? "ru" : "en";
}

class I18n {
  locale = $state<Locale>(detectLocale());
  t = $derived(dictionaries[this.locale]);

  set(locale: Locale) {
    this.locale = locale;
    document.documentElement.lang = locale;
  }
}

export const i18n = new I18n();

/** Fills `{name}` placeholders: fmt("{n} files", { n: 3 }). */
export function fmt(template: string, vars: Record<string, string | number>): string {
  return template.replace(/\{(\w+)\}/g, (m, key: string) => (key in vars ? String(vars[key]) : m));
}

/**
 * Picks a plural form from "one|few|many" (Russian) or "one|other" (English), then fills {n}.
 */
export function plural(forms: string, n: number, locale: Locale): string {
  const list = forms.split("|");
  const rule = new Intl.PluralRules(locale).select(n);
  const order = locale === "ru" ? ["one", "few", "many"] : ["one", "other"];
  const idx = Math.max(0, order.indexOf(rule));
  return fmt(list[Math.min(idx, list.length - 1)], { n });
}

export function formatSize(bytes: number, locale: Locale): string {
  const units = locale === "ru" ? ["Б", "КБ", "МБ", "ГБ"] : ["B", "KB", "MB", "GB"];
  let value = bytes;
  let i = 0;
  while (value >= 1024 && i < units.length - 1) {
    value /= 1024;
    i++;
  }
  return `${value < 10 && i > 0 ? value.toFixed(1) : Math.round(value)} ${units[i]}`;
}
