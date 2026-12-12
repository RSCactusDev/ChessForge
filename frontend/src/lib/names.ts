/** A person's name as stored (players and tournament entries alike). */
export type Named = { surname: string; firstName: string };

/** Lithuanian collation for every name sort, in both UI languages (CLAUDE.md). */
export const ltCollator = new Intl.Collator("lt");

/** "Surname, First name", exactly as stored. */
export function displayName(person: Named): string {
  return `${person.surname}, ${person.firstName}`;
}

/** Orders people by surname, then first name, in Lithuanian alphabetical order. */
export function compareNames(a: Named, b: Named): number {
  return ltCollator.compare(a.surname, b.surname) || ltCollator.compare(a.firstName, b.firstName);
}

/** Lower case without accents, so "zemaityte" finds "Žemaitytė". */
export function foldForSearch(text: string): string {
  return text
    .toLocaleLowerCase("lt")
    .normalize("NFD")
    .replace(/\p{Mn}/gu, "");
}

/** Whether every word of `search` appears in one of `fields`, ignoring case and accents. */
export function matchesWords(fields: readonly (string | number | null)[], search: string): boolean {
  const haystack = foldForSearch(fields.map((f) => f ?? "").join(" "));
  return foldForSearch(search)
    .split(/\s+/)
    .filter(Boolean)
    .every((word) => haystack.includes(word));
}
