import { pieceLetters } from "@/components/MiniBoard";
import { isPrintTemplate } from "@/components/print/template";
import type { PrintT } from "@/components/print/usePrintT";
import type { Language, PrintTemplate, StartPositionBoard } from "@/lib/bindings";
import { isLanguage } from "@/lib/language";
import { type Category, isActive, parseCategory, writeCategory } from "../category";

export const PRINT_KINDS = [
  "pairings",
  "slips",
  "standings",
  "crosstable",
  "playerList",
  "colors",
  "report",
] as const;
export type PrintKind = (typeof PRINT_KINDS)[number];

/** The parts of a tournament report, in print order. */
export const REPORT_PARTS = [
  "playerList",
  "allPairings",
  "standings",
  "crosstable",
  "colors",
] as const;
export type ReportPart = (typeof REPORT_PARTS)[number];

export type PrintOptions = {
  language: Language;
  /** The look (classical, modern or charming). */
  template: PrintTemplate;
  /** Pairings and slips: the round. Standings and crosstable: counted up to (`null` = latest). */
  round: number | null;
  /** Pairings: print results (after the round) or leave them blank (to post before). */
  results: boolean;
  /** Standings: add the rating change column. */
  ratingChange: boolean;
  /** Final standings: add the local rating columns. */
  localRating: boolean;
  /** Crosstable: rows in start-number order instead of ranking order. */
  byStartNumber: boolean;
  /** Standings: only the players of this category (`null` = everyone). */
  category: Category | null;
  /** Report: the parts to include (in REPORT_PARTS order). */
  parts: readonly ReportPart[];
};

/** The route of a printout. */
export function printPath(tournament: number, kind: PrintKind, o: PrintOptions): string {
  const search = new URLSearchParams({ lang: o.language });
  if (o.template !== "classical") search.set("tpl", o.template);
  if (o.round !== null) search.set("round", String(o.round));
  if (kind === "pairings" && o.results) search.set("results", "1");
  const report = kind === "report";
  if ((kind === "standings" || report) && o.ratingChange) search.set("rating", "1");
  if ((kind === "standings" || report) && o.localRating) search.set("local", "1");
  if ((kind === "crosstable" || report) && o.byStartNumber) search.set("order", "start");
  if (kind === "standings" && o.category) writeCategory(search, o.category);
  if (report) search.set("parts", o.parts.join(","));
  return `/print/tournaments/${tournament}/${kind}?${search}`;
}

/** Reads a printout's options from its URL, falling back to the app's language. */
export function parsePrintOptions(search: URLSearchParams, appLanguage: Language): PrintOptions {
  const lang = search.get("lang") ?? "";
  const round = Number(search.get("round"));
  const category = parseCategory(search);
  return {
    language: isLanguage(lang) ? lang : appLanguage,
    template: parseTemplate(search.get("tpl")),
    round: Number.isInteger(round) && round > 0 ? round : null,
    results: search.get("results") === "1",
    ratingChange: search.get("rating") === "1",
    localRating: search.get("local") === "1",
    byStartNumber: search.get("order") === "start",
    category: isActive(category) ? category : null,
    parts: parseParts(search.get("parts")),
  };
}

/** The template named in the URL ("tpl"); classical if absent or unknown. */
export function parseTemplate(value: string | null): PrintTemplate {
  return isPrintTemplate(value) ? value : "classical";
}

/** The report parts named in `parts` ("playerList,standings"), in print order; all if absent. */
export function parseParts(parts: string | null): ReportPart[] {
  if (parts === null) return [...REPORT_PARTS];
  const named = parts.split(",");
  return REPORT_PARTS.filter((part) => named.includes(part));
}

/** Round columns that still fit on a portrait A4 colors sheet. */
const PORTRAIT_COLOR_ROUNDS = 18;

/** Whether the colors sheet needs a landscape page. */
export function colorsNeedLandscape(rounds: number): boolean {
  return rounds > PORTRAIT_COLOR_ROUNDS;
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

/**
 * " (6)": the start number after the name, in ranking order (rows numbered by
 * place). Rows ordered by start number (`labels`) are numbered by it already.
 */
export function startNumberNote(startNumber: number | null, labels?: readonly number[]): string {
  return labels || startNumber == null ? "" : ` (${startNumber})`;
}

/** Standings or crosstable after the last round (medals are for final places only). */
export function isFinalSheet(sheet: { afterRound: number; roundCount: number }): boolean {
  return sheet.afterRound > 0 && sheet.afterRound === sheet.roundCount;
}

/** "Position No. 518 (RNBQKBNR)", for one-line places. */
export function startPositionText(position: StartPositionBoard, t: PrintT["t"]): string {
  return `${t("chess960.position", { number: position.number })} (${pieceLetters(position.backRank, t)})`;
}
