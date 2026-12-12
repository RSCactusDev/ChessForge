import type { Player_Serialize as Player } from "@/lib/bindings";
import {
  compareNames as compareNamed,
  displayName as displayNamed,
  matchesWords,
} from "@/lib/names";

/** "Surname, First name", exactly as stored. */
export function displayName(player: Player): string {
  return displayNamed(player.details);
}

/** Orders players by surname, then first name, in Lithuanian alphabetical order. */
export function compareNames(a: Player, b: Player): number {
  return compareNamed(a.details, b.details);
}

/**
 * Whether a player matches a search: every word must appear in the name, FIDE ID or
 * club. Case and accents are ignored. An empty search matches everyone.
 */
export function matchesSearch(player: Player, search: string): boolean {
  const { surname, firstName, fideId, club } = player.details;
  return matchesWords([surname, firstName, fideId, club], search);
}
