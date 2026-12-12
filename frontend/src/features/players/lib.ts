import type { Player_Serialize as Player } from "@/lib/bindings";

/** Lithuanian collation for every name sort, in both UI languages (CLAUDE.md). */
const collator = new Intl.Collator("lt");

/** "Surname, First name", exactly as stored. */
export function displayName(player: Player): string {
  return `${player.details.surname}, ${player.details.firstName}`;
}

/** Orders players by surname, then first name, in Lithuanian alphabetical order. */
export function compareNames(a: Player, b: Player): number {
  return (
    collator.compare(a.details.surname, b.details.surname) ||
    collator.compare(a.details.firstName, b.details.firstName)
  );
}

/** Lower case without accents, so "zemaityte" finds "Žemaitytė". */
function fold(text: string): string {
  return text
    .toLocaleLowerCase("lt")
    .normalize("NFD")
    .replace(/\p{Mn}/gu, "");
}

/**
 * Whether a player matches a search: every word must appear in the name, FIDE ID or
 * club. Case and accents are ignored. An empty search matches everyone.
 */
export function matchesSearch(player: Player, search: string): boolean {
  const { surname, firstName, fideId, club } = player.details;
  const haystack = fold([surname, firstName, fideId ?? "", club ?? ""].join(" "));
  return fold(search)
    .split(/\s+/)
    .filter(Boolean)
    .every((word) => haystack.includes(word));
}
