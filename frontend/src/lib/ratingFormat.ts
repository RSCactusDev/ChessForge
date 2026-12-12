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
