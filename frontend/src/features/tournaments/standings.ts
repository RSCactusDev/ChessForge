import type { TFunction } from "i18next";
import type {
  AbsenceKind,
  CrossGame,
  RoundAbsence,
  RoundColor,
  TiebreakValue,
} from "@/lib/bindings";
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

/**
 * A round in the colors table: ○ White, ● Black, + pairing bye, ½ requested
 * ½-point bye, 0 absent, – not played.
 */
export function colorSymbol(color: RoundColor): string {
  switch (color) {
    case "white":
      return "○";
    case "black":
      return "●";
    case "bye":
      return "+";
    case "halfPointBye":
      return "½";
    case "zeroPointBye":
      return "0";
    case "none":
      return "–";
  }
}

/** Rounds of one absence kind, in round order. */
export function absenceRounds(absences: readonly RoundAbsence[], kind: AbsenceKind): number[] {
  return absences.filter((a) => a.kind === kind).map((a) => a.round);
}

/**
 * The note after a player's name in a crosstable: rounds with the pairing bye,
 * a ½-point bye and an absence, e.g. "Bye: round 3; Absent: round 5".
 * `keys` picks the screen texts (`standings`) or the shorter print texts (`print`).
 */
export function unpairedNote(
  t: TFunction,
  keys: "standings" | "print",
  byes: readonly number[],
  absences: readonly RoundAbsence[],
): string {
  const [byeKey, halfKey, absentKey] =
    keys === "standings"
      ? (["standings.byes", "standings.halfByes", "standings.absentRounds"] as const)
      : (["print.byeRounds", "print.halfByeRounds", "print.absentRounds"] as const);
  const parts: [string, number[]][] = [
    [byeKey, [...byes]],
    [halfKey, absenceRounds(absences, "halfPointBye")],
    [absentKey, absenceRounds(absences, "zeroPointBye")],
  ];
  return parts
    .filter(([, rounds]) => rounds.length > 0)
    .map(([key, rounds]) => t(key, { rounds: rounds.join(", ") }))
    .join("; ");
}
