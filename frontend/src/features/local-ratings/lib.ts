import type {
  LocalRating_Serialize as LocalRating,
  LocalRatings_Serialize as LocalRatings,
  TimeControl,
} from "@/lib/bindings";

export const TIME_CONTROLS = [
  "standard",
  "rapid",
  "blitz",
] as const satisfies readonly TimeControl[];

/** A rating typed in a form: a whole number from 1 to 3500, else `null`. */
export function parseRating(text: string): number | null {
  const trimmed = text.trim();
  if (!/^\d{1,4}$/.test(trimmed)) return null;
  const rating = Number(trimmed);
  return rating >= 1 && rating <= 3500 ? rating : null;
}

/** The change in the player's latest tournament, or null without one. */
export function lastChange(line: LocalRating): number | null {
  return line.history.at(-1)?.report.change ?? null;
}

/** Each player's local rating in `timeControl`, by shared player ID. */
export function localRatingByPlayer(
  ratings: LocalRatings,
  timeControl: TimeControl,
): Map<number, number> {
  return new Map(ratings[timeControl].map((l) => [l.player, l.rating]));
}

/** A tournament's end date as "12 Dec 2026" / "2026-12-12" in the language. */
export function formatDay(isoDate: string, locale: string): string {
  return new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeZone: "UTC" }).format(
    new Date(`${isoDate}T00:00:00Z`),
  );
}
