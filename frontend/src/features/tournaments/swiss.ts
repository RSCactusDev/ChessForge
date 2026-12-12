import type {
  Absence,
  AbsenceKind,
  Color,
  TournamentDetails_Serialize as Tournament,
  TournamentPlayer_Serialize as TournamentPlayer,
} from "@/lib/bindings";

// Mirrors the Swiss rules in chessforge-domain (lifecycle.rs) so the byes dialog
// can explain what isn't allowed. Rust has the final say.

/** A color drawn by lot, for round 1 of a Swiss (the domain has no randomness). */
export function drawLot(random: () => number = secureRandom): Color {
  return random() < 0.5 ? "white" : "black";
}

function secureRandom(): number {
  return (crypto.getRandomValues(new Uint32Array(1))[0] ?? 0) / 2 ** 32;
}

export const isSwiss = (t: Tournament) => t.settings.pairingSystem === "swissDutch";

/** Whether `player` has withdrawn by round `round` (so isn't paired in it). */
export function withdrawnBy(t: Tournament, player: number, round: number): boolean {
  return t.withdrawals.some((w) => w.player === player && w.fromRound <= round);
}

/** The players to pair in round `round`, in start-number order. */
export function playersToPair(t: Tournament, round: number): TournamentPlayer[] {
  return t.players
    .filter((p) => !withdrawnBy(t, p.id, round))
    .sort((a, b) => (a.startNumber ?? 0) - (b.startNumber ?? 0));
}

/** ½-point byes `player` has had so far. */
export function halfByesUsed(t: Tournament, player: number): number {
  return t.rounds.filter((r) =>
    r.absences.some((a) => a.player === player && a.kind === "halfPointBye"),
  ).length;
}

/** Why `player` can't have a ½-point bye in round `round`, or `null` if they can. */
export function halfByeBlocked(
  t: Tournament,
  round: number,
  player: number,
): "lastRounds" | "limit" | null {
  const { noHalfByesLast, maxHalfByes } = t.settings.swiss;
  if (round + noHalfByesLast > t.roundCount) return "lastRounds";
  if (halfByesUsed(t, player) >= maxHalfByes) return "limit";
  return null;
}

/** The absences to send: every player not marked as playing. */
export function absencesOf(choices: ReadonlyMap<number, AbsenceKind>): Absence[] {
  return [...choices].map(([player, kind]) => ({ player, kind }));
}

/** Mirrors `SwissSettings::recommended_max_rounds`: half the players. */
export const recommendedMaxRounds = (players: number) => Math.floor(players / 2);

/**
 * Mirrors `SwissSettings::too_many_rounds_for`: more rounds than half the players
 * (a rule of thumb; late rounds may have no pairing without a rematch).
 */
export const tooManySwissRounds = (rounds: number, players: number) =>
  players >= 2 && rounds > recommendedMaxRounds(players);
