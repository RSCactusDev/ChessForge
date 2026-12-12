import type { Language } from "@/lib/bindings";

export const LANGUAGES = ["lt", "en"] as const satisfies readonly Language[];
export const DEFAULT_LANGUAGE: Language = "lt";

/** Intl locale used for dates and numbers. */
export const INTL_LOCALE: Record<Language, string> = {
  lt: "lt-LT",
  en: "en-GB",
};

export function isLanguage(value: string): value is Language {
  return (LANGUAGES as readonly string[]).includes(value);
}

/**
 * Language for the first launch: the system language if it's one we support,
 * otherwise Lithuanian. `systemLanguages` is e.g. `navigator.languages`.
 */
export function pickInitialLanguage(systemLanguages: readonly string[]): Language {
  for (const tag of systemLanguages) {
    const primary = tag.toLowerCase().split("-")[0] ?? "";
    if (isLanguage(primary)) return primary;
  }
  return DEFAULT_LANGUAGE;
}
