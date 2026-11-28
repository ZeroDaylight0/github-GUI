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
