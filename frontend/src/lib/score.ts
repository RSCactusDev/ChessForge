/** A score in half-points as shown everywhere: 7 → "3½", 1 → "½", 0 → "0". */
export function formatPoints(halfPoints: number): string {
  const whole = Math.floor(halfPoints / 2);
  if (halfPoints % 2 === 0) return String(whole);
  return whole === 0 ? "½" : `${whole}½`;
}

/** A value in quarter-points: 259 → "64¾", 2 → "½", 0 → "0". */
export function formatQuarterPoints(quarters: number): string {
  const whole = Math.floor(quarters / 4);
  const fraction = ["", "¼", "½", "¾"][quarters % 4] ?? "";
  if (fraction === "") return String(whole);
  return whole === 0 ? fraction : `${whole}${fraction}`;
}

/** A place, or a shared place as "3–4". */
export function formatPlace(place: number, placeTo: number): string {
  return place === placeTo ? String(place) : `${place}–${placeTo}`;
}
