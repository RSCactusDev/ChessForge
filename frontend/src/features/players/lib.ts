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
 * city or club. Case and accents are ignored. An empty search matches everyone.
 */
export function matchesSearch(player: Player, search: string): boolean {
  const { surname, firstName, fideId, city, club } = player.details;
  return matchesWords([surname, firstName, fideId, city, club], search);
}

/** Which of a rating update's three ratings change, in display order. */
export const RATING_KINDS = ["standard", "rapid", "blitz"] as const;
export type RatingKind = (typeof RATING_KINDS)[number];

/** "1800 → 1812", "– → 1750", or just "1900" when it stays the same. */
export function ratingChange(before: number | null, after: number | null): string {
  const text = (r: number | null) => (r === null ? "–" : String(r));
  return before === after ? text(after) : `${text(before)} → ${text(after)}`;
}
