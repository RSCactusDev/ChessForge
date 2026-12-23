import type { GameKind, WinDrawLoss } from "@/lib/bindings";

export const GAME_KINDS = ["chess", "checkers", "chess960"] as const satisfies readonly GameKind[];

/** What the statistics count: a year (null = all) and a game (null = all). */
export type StatisticsFilter = { year: number | null; game: GameKind | null };

/** The filter and the opened player, kept in the page's address. */
export function parseStatisticsSearch(search: URLSearchParams): StatisticsFilter & {
  player: number | null;
} {
  const whole = (key: string) => {
    const text = search.get(key) ?? "";
    return /^[1-9]\d*$/.test(text) ? Number(text) : null;
  };
  const game = search.get("game");
  return {
    year: whole("year"),
    game: GAME_KINDS.find((g) => g === game) ?? null,
    player: whole("player"),
  };
}

export function statisticsPath(filter: StatisticsFilter, player: number | null = null): string {
  const search = new URLSearchParams();
  if (filter.year !== null) search.set("year", String(filter.year));
  if (filter.game !== null) search.set("game", filter.game);
  if (player !== null) search.set("player", String(player));
  const query = search.toString();
  return `/statistics${query ? `?${query}` : ""}`;
}

/** Points scored, in half-points. */
export function halfPoints(record: WinDrawLoss): number {
  return 2 * record.wins + record.draws;
}

/** A share of a whole as a percentage in the language: "45 %" / "45%". */
export function formatShare(part: number, whole: number, locale: string): string {
  return new Intl.NumberFormat(locale, { style: "percent", maximumFractionDigits: 0 }).format(
    whole === 0 ? 0 : part / whole,
  );
}

/** One point of the rating line. */
export type RatingPoint = { key: string; rating: number; label: string };

/** Round numbers for the rating axis: two to five of them, around all the ratings. */
export function ratingTicks(ratings: readonly number[]): number[] {
  const low = Math.min(...ratings);
  const high = Math.max(...ratings);
  const step = [10, 20, 50, 100, 200, 500, 1000].find((s) => (high - low) / s <= 3) ?? 2000;
  const first = Math.floor(low / step) * step;
  const last = Math.max(Math.ceil(high / step) * step, first + step);
  return Array.from({ length: (last - first) / step + 1 }, (_, i) => first + i * step);
}
