import type { Language } from "@/lib/bindings";
import { isLanguage } from "@/lib/language";

export const PRINT_KINDS = ["pairings", "slips", "standings", "crosstable"] as const;
export type PrintKind = (typeof PRINT_KINDS)[number];

export type PrintOptions = {
  language: Language;
  /** Pairings and slips: the round. Standings and crosstable: counted up to (`null` = latest). */
  round: number | null;
  /** Pairings: print results (after the round) or leave them blank (to post before). */
  results: boolean;
  /** Standings: add the rating change column. */
  ratingChange: boolean;
};

/** The route of a printout. */
export function printPath(tournament: number, kind: PrintKind, o: PrintOptions): string {
  const search = new URLSearchParams({ lang: o.language });
  if (o.round !== null) search.set("round", String(o.round));
  if (kind === "pairings" && o.results) search.set("results", "1");
  if (kind === "standings" && o.ratingChange) search.set("rating", "1");
  return `/print/tournaments/${tournament}/${kind}?${search}`;
}

/** Reads a printout's options from its URL, falling back to the app's language. */
export function parsePrintOptions(search: URLSearchParams, appLanguage: Language): PrintOptions {
  const lang = search.get("lang") ?? "";
  const round = Number(search.get("round"));
  return {
    language: isLanguage(lang) ? lang : appLanguage,
    round: Number.isInteger(round) && round > 0 ? round : null,
    results: search.get("results") === "1",
    ratingChange: search.get("rating") === "1",
  };
}

/** Splits items into pages of `size` (the last page may be partly empty). */
export function chunk<T>(items: readonly T[], size: number): T[][] {
  const pages: T[][] = [];
  for (let i = 0; i < items.length; i += size) pages.push(items.slice(i, i + size));
  return pages;
}

/** Result slips per A4 sheet. */
export const SLIPS_PER_PAGE = 4;

/** Crosstable result columns that still fit on a portrait A4 page. */
const PORTRAIT_RESULT_COLUMNS = 12;

/** Whether a crosstable needs a landscape page: one column per opponent and cycle. */
export function crosstableNeedsLandscape(players: number, gamesPerPair: number): boolean {
  return players * gamesPerPair > PORTRAIT_RESULT_COLUMNS;
}

/** Swiss round columns ("12w½") that still fit on a portrait A4 page. */
const PORTRAIT_SWISS_ROUNDS = 7;

/** Whether a crosstable sheet needs a landscape page (Swiss: one column per round). */
export function sheetNeedsLandscape(sheet: {
  swiss: boolean;
  gamesPerPair: number;
  lines: readonly { rounds: readonly unknown[] }[];
}): boolean {
  if (sheet.swiss) return (sheet.lines[0]?.rounds.length ?? 0) > PORTRAIT_SWISS_ROUNDS;
  return crosstableNeedsLandscape(sheet.lines.length, sheet.gamesPerPair);
}

/** Whether a pairings line shows its result: always for forfeits known in advance. */
export function showsResult(
  line: { result: unknown; decidedByWithdrawal: boolean },
  withResults: boolean,
): boolean {
  return line.result !== null && (withResults || line.decidedByWithdrawal);
}

/** A safe file name from its parts: "Vilniaus taurė - Rato poros - 3 ratas.pdf". */
export function pdfFileName(parts: readonly string[]): string {
  return safeFileName(parts, "pdf");
}

/** A file name from `parts` joined with " - ", safe on macOS and Windows. */
export function safeFileName(parts: readonly string[], extension: string): string {
  const name = parts
    .map((part) => part.trim())
    .filter(Boolean)
    .join(" - ")
    // Characters that aren't allowed in file names on macOS or Windows.
    .replace(/[/\\:*?"<>|]/g, "-")
    .replace(/\s+/g, " ")
    .trim();
  return `${name || "ChessForge"}.${extension}`;
}
