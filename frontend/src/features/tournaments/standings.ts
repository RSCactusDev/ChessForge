import type { CrossGame, RoundColor, TiebreakValue } from "@/lib/bindings";
import { formatPoints, formatQuarterPoints } from "@/lib/score";

/** A tiebreak value in its own unit; `null` (doesn't apply) shows as empty. */
export function formatTiebreak(value: TiebreakValue | null): string {
  if (value === null) return "";
  switch (value.unit) {
    case "points":
      return formatPoints(value.value);
    case "quarterPoints":
      return formatQuarterPoints(value.value);
    case "count":
      return String(value.value);
  }
}

/** A crosstable game: 1, ½, 0, or + / - when decided by forfeit. */
export function crossSymbol(game: CrossGame): string {
  if (game.forfeit) return game.points > 0 ? "+" : "-";
  return formatPoints(game.points);
}

/**
 * The cell's games laid out in `slots` places (one per cycle), by round order:
 * a game in the second cycle goes to slot 2 even if the first-cycle game is missing.
 */
export function cellSlots(
  games: readonly CrossGame[],
  slots: number,
  roundsPerCycle: number,
): (CrossGame | null)[] {
  const out: (CrossGame | null)[] = Array.from({ length: slots }, () => null);
  for (const game of games) {
    const slot = roundsPerCycle > 0 ? Math.floor((game.round - 1) / roundsPerCycle) : 0;
    const index = Math.min(Math.max(slot, 0), slots - 1);
    out[index] = game;
  }
  return out;
}

/** A round in the colors table: ○ White, ● Black, + bye, – not played. */
export function colorSymbol(color: RoundColor): string {
  switch (color) {
    case "white":
      return "○";
    case "black":
      return "●";
    case "bye":
      return "+";
    case "none":
      return "–";
  }
}
