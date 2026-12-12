import type { RatingReport_Serialize as RatingReport } from "@/lib/bindings";

const MAX_K = 40;

/** A whole rating change with its sign: "+12", "−5", "0". */
export function formatChange(change: number, locale: string): string {
  return new Intl.NumberFormat(locale, { signDisplay: "exceptZero" }).format(change);
}

/** Hundredths with two decimals in the current language; `signed` adds + / −. */
export function formatHundredths(hundredths: number, locale: string, signed = false): string {
  return new Intl.NumberFormat(locale, {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
    signDisplay: signed ? "exceptZero" : "auto",
  }).format(hundredths / 100);
}

/** A typed K-factor: a whole number from 1 to 40, or `null` if it isn't one. */
export function parseKFactor(text: string): number | null {
  const trimmed = text.trim();
  if (!/^\d{1,2}$/.test(trimmed)) return null;
  const k = Number(trimmed);
  return k >= 1 && k <= MAX_K ? k : null;
}

/** Rated players whose K the arbiter hasn't confirmed yet. */
export function unconfirmedKCount(reports: readonly RatingReport[]): number {
  return reports.filter((r) => r.rating !== null && !r.kConfirmed).length;
}
