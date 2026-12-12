/** A score in half-points as shown everywhere: 7 → "3½", 1 → "½", 0 → "0". */
export function formatPoints(halfPoints: number): string {
  const whole = Math.floor(halfPoints / 2);
  if (halfPoints % 2 === 0) return String(whole);
  return whole === 0 ? "½" : `${whole}½`;
}
