import type {
  EntryRating,
  Date as IsoDate,
  PairingSystem,
  Tiebreak,
  TimeControl,
  TournamentPlayer_Serialize as TournamentPlayer,
} from "@/lib/bindings";
import { compareNames } from "@/lib/names";
import { ratingIn } from "@/lib/timeControl";

export const TIME_CONTROLS = [
  "standard",
  "rapid",
  "blitz",
  "checkers",
] as const satisfies readonly TimeControl[];
export const TIEBREAKS = [
  "directEncounter",
  "sonnebornBerger",
  "wins",
  "gamesWon",
  "koya",
  "buchholzCut1",
  "buchholz",
] as const satisfies readonly Tiebreak[];
/** The default order for round-robin (spec §7). */
export const DEFAULT_TIEBREAKS: Tiebreak[] = ["directEncounter", "sonnebornBerger", "wins", "koya"];
/** The default order for Swiss (spec §7). */
export const SWISS_DEFAULT_TIEBREAKS: Tiebreak[] = [
  "buchholzCut1",
  "buchholz",
  "sonnebornBerger",
  "wins",
];

/** Buchholz tiebreaks are for Swiss only (FIDE C.07 Art. 8; mirrors `is_swiss_only`). */
export const isSwissOnlyTiebreak = (tb: Tiebreak) => tb === "buchholz" || tb === "buchholzCut1";

export const defaultTiebreaks = (system: PairingSystem): Tiebreak[] => [
  ...(system === "swissDutch" ? SWISS_DEFAULT_TIEBREAKS : DEFAULT_TIEBREAKS),
];

/** A `YYYY-MM-DD` date as a UTC midnight, so formatting never shifts the day. */
function utc(date: IsoDate): Date {
  const [y = 0, m = 1, d = 1] = date.split("-").map(Number);
  return new Date(Date.UTC(y, m - 1, d));
}

/** "5–7 Dec 2026" / "2026 m. gruodžio 5–7 d.", in the current language. */
export function formatDateRange(start: IsoDate, end: IsoDate, locale: string): string {
  const format = new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeZone: "UTC" });
  return start === end ? format.format(utc(start)) : format.formatRange(utc(start), utc(end));
}

export { today } from "@/lib/today";

/** A player's rating for the tournament's time control (`null` = unrated). */
export function ratingFor(player: TournamentPlayer, timeControl: TimeControl): number | null {
  return ratingIn(player.ratings, timeControl);
}

/**
 * Chess + checkers: each player's local checkers rating before the tournament, shown
 * beside the chess rating; `undefined` for single-game tournaments.
 */
export function checkersRatingsOf(tournament: {
  settings: { mixedGames: boolean };
  checkersRatings: EntryRating[];
}): ReadonlyMap<number, number> | undefined {
  if (!tournament.settings.mixedGames) return undefined;
  return new Map(tournament.checkersRatings.map((r) => [r.player, r.rating]));
}

/** Entered players by start number once assigned, otherwise by name. */
export function orderedPlayers(players: readonly TournamentPlayer[]): TournamentPlayer[] {
  return [...players].sort(
    (a, b) =>
      (a.startNumber ?? Number.MAX_SAFE_INTEGER) - (b.startNumber ?? Number.MAX_SAFE_INTEGER) ||
      compareNames(a, b),
  );
}

/** A seed for the random draw, from the system's secure random generator. */
export function randomSeed(): number {
  return crypto.getRandomValues(new Uint32Array(1))[0] ?? 0;
}

/**
 * Checks typed start numbers: each must be a whole number from 1 to n, used once.
 * Returns the IDs of entries with a problem (empty when all is well).
 */
export function invalidStartNumbers(numbers: ReadonlyMap<number, string>): Set<number> {
  const n = numbers.size;
  const bad = new Set<number>();
  const seen = new Map<number, number>();
  for (const [id, text] of numbers) {
    const value = Number(text.trim());
    if (!/^\d+$/.test(text.trim()) || value < 1 || value > n) {
      bad.add(id);
      continue;
    }
    const other = seen.get(value);
    if (other !== undefined) {
      bad.add(id);
      bad.add(other);
    }
    seen.set(value, id);
  }
  return bad;
}

/** Moves the item at `index` by `delta` places; out-of-range moves change nothing. */
export function moveItem<T>(list: readonly T[], index: number, delta: number): T[] {
  const target = index + delta;
  const copy = [...list];
  if (index < 0 || index >= list.length || target < 0 || target >= list.length) return copy;
  const [item] = copy.splice(index, 1);
  if (item !== undefined) copy.splice(target, 0, item);
  return copy;
}

/** Tiebreaks not yet in the list that `system` allows, in their usual order. */
export function unusedTiebreaks(list: readonly Tiebreak[], system: PairingSystem): Tiebreak[] {
  return TIEBREAKS.filter(
    (tb) => !list.includes(tb) && (system === "swissDutch" || !isSwissOnlyTiebreak(tb)),
  );
}
