import type {
  LocalRating_Serialize as LocalRating,
  LocalRatingReport_Serialize as LocalRatingReport,
  LocalRatings_Serialize as LocalRatings,
  TimeControl,
} from "@/lib/bindings";
import type { LocalStandings } from "@/lib/localStanding";

export const TIME_CONTROLS = [
  "standard",
  "rapid",
  "blitz",
  "checkers",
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

/** Each rated player's local rating after the tournament and its change. */
export function localStandings(reports: readonly LocalRatingReport[]): LocalStandings {
  // A chess + checkers tournament has a chess and a checkers report per player: the
  // standings show the chess one (the checkers one is on the rating-changes page).
  const chess = reports.filter((r) => r.timeControl !== "checkers");
  const shown = chess.length > 0 ? chess : reports;
  return new Map(shown.map((r) => [r.player, { after: r.after, change: r.change }]));
}

/** Reports split by the rating they count for, in the order they first appear. */
export function reportsByTimeControl(
  reports: readonly LocalRatingReport[],
): [LocalRatingReport["timeControl"], LocalRatingReport[]][] {
  const groups = new Map<LocalRatingReport["timeControl"], LocalRatingReport[]>();
  for (const r of reports) {
    const list = groups.get(r.timeControl) ?? [];
    list.push(r);
    groups.set(r.timeControl, list);
  }
  return [...groups];
}

/**
 * Local ratings fit only the final standings of a finished tournament that is
 * rated locally (`afterRound` null = the latest closed round).
 */
export function localRatingShown(t: {
  finished: boolean;
  ratedLocally: boolean;
  afterRound: number | null;
  roundCount: number;
}): boolean {
  return t.finished && t.ratedLocally && (t.afterRound === null || t.afterRound === t.roundCount);
}
