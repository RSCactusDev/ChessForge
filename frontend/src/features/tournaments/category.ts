import type { TFunction } from "i18next";
import type { CategoryFilter_Serialize as Category, Sex } from "@/lib/bindings";

export type { Category };

export const NO_CATEGORY: Category = { city: null, under: null, sex: null };

/** The oldest age limit that makes sense to type. */
export const MAX_AGE_LIMIT = 120;

export function isActive(category: Category): boolean {
  return category.city !== null || category.under !== null || category.sex !== null;
}

/** An age limit as typed; `null` when empty or not a whole number from 1 to 120. */
export function parseAgeLimit(text: string | null): number | null {
  if (!text || !/^\d{1,3}$/.test(text.trim())) return null;
  const age = Number(text);
  return age >= 1 && age <= MAX_AGE_LIMIT ? age : null;
}

/** Reads the filter from an address (`?city=…&under=16&sex=female`). */
export function parseCategory(search: URLSearchParams): Category {
  const sex = search.get("sex");
  const known: Sex | null = sex === "male" || sex === "female" ? sex : null;
  return {
    city: search.get("city") || null,
    under: parseAgeLimit(search.get("under")),
    sex: known,
  };
}

/** Writes the filter into an address, leaving its other parts as they are. */
export function writeCategory(search: URLSearchParams, category: Category): void {
  for (const key of ["city", "under", "sex"] as const) {
    const value = category[key];
    if (value === null) search.delete(key);
    else search.set(key, String(value));
  }
}

/** "Šiauliai, under 16, women", as shown in headings; empty without a filter. */
export function categoryLabel(t: TFunction, category: Category): string {
  return [
    category.city,
    category.under === null ? null : t("standings.category.underAge", { age: category.under }),
    category.sex === null ? null : t(`standings.category.sexes.${category.sex}`),
  ]
    .filter((part) => part !== null)
    .join(", ");
}

/** The details a filter needs, e.g. "city, birth year". */
export function neededDetails(t: TFunction, category: Category): string {
  return [
    category.city === null ? null : t("standings.category.detail.city"),
    category.under === null ? null : t("standings.category.detail.birthYear"),
    category.sex === null ? null : t("standings.category.detail.sex"),
  ]
    .filter((part) => part !== null)
    .join(", ");
}

/**
 * The cities to choose from, in Lithuanian order. Spellings that differ only in
 * upper and lower case are one city.
 */
export function cityOptions(players: readonly { city: string | null }[]): string[] {
  const byKey = new Map<string, string>();
  for (const { city } of players) {
    const name = city?.trim();
    if (name && !byKey.has(name.toLowerCase())) byKey.set(name.toLowerCase(), name);
  }
  return [...byKey.values()].sort(new Intl.Collator("lt").compare);
}
