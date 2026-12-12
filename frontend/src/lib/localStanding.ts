import type { TournamentPlayerId } from "@/lib/bindings";

/** A player's local rating after a tournament and the change it brought. */
export type LocalStanding = { after: number; change: number };
export type LocalStandings = ReadonlyMap<TournamentPlayerId, LocalStanding>;
