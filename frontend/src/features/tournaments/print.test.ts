import { describe, expect, it } from "vitest";
import i18n from "@/lib/i18n";
import { INTL_LOCALE } from "@/lib/language";
import {
  chunk,
  crosstableNeedsLandscape,
  parseParts,
  parsePrintOptions,
  printPath,
  REPORT_PARTS,
  SLIPS_PER_PAGE,
  showsResult,
} from "./print/lib";
import { afterRoundTitle } from "./print/StandingsSheet";

describe("print routes", () => {
  it("carries the options in the URL and reads them back", () => {
    const options = {
      language: "en" as const,
      template: "classical" as const,
      round: 3,
      results: true,
      ratingChange: false,
      localRating: false,
      byStartNumber: false,
      category: null,
      parts: [...REPORT_PARTS],
    };
    const path = printPath(7, "pairings", options);
    expect(path).toBe("/print/tournaments/7/pairings?lang=en&round=3&results=1");
    const search = new URLSearchParams(path.split("?")[1]);
    expect(parsePrintOptions(search, "lt")).toEqual(options);
  });

  it("only adds the options that apply to the printout", () => {
    const options = {
      language: "lt" as const,
      template: "classical" as const,
      round: null,
      results: true,
      ratingChange: true,
      localRating: true,
      byStartNumber: true,
      category: null,
      parts: [...REPORT_PARTS],
    };
    expect(printPath(1, "standings", options)).toBe(
      "/print/tournaments/1/standings?lang=lt&rating=1&local=1",
    );
    expect(parsePrintOptions(new URLSearchParams("local=1"), "lt").localRating).toBe(true);
    expect(printPath(1, "crosstable", options)).toBe(
      "/print/tournaments/1/crosstable?lang=lt&order=start",
    );
    expect(parsePrintOptions(new URLSearchParams("order=start"), "lt").byStartNumber).toBe(true);
  });

  it("carries the category for the standings only", () => {
    const options = {
      language: "lt" as const,
      template: "classical" as const,
      round: null,
      results: false,
      ratingChange: false,
      localRating: false,
      byStartNumber: false,
      category: { city: "Šiauliai", under: 16, sex: null },
      parts: [...REPORT_PARTS],
    };
    const search = new URLSearchParams(printPath(1, "standings", options).split("?")[1]);
    expect(parsePrintOptions(search, "lt")).toEqual(options);
    expect(printPath(1, "crosstable", options)).toBe("/print/tournaments/1/crosstable?lang=lt");
  });

  it("carries the template, classical when absent or unknown", () => {
    const options = {
      language: "lt" as const,
      template: "charming" as const,
      round: null,
      results: false,
      ratingChange: false,
      localRating: false,
      byStartNumber: false,
      category: null,
      parts: [...REPORT_PARTS],
    };
    const path = printPath(2, "standings", options);
    expect(path).toBe("/print/tournaments/2/standings?lang=lt&tpl=charming");
    expect(parsePrintOptions(new URLSearchParams(path.split("?")[1]), "lt").template).toBe(
      "charming",
    );
    expect(parsePrintOptions(new URLSearchParams("tpl=fancy"), "lt").template).toBe("classical");
    expect(parsePrintOptions(new URLSearchParams(""), "lt").template).toBe("classical");
  });

  it("lists the report's parts in print order", () => {
    const options = {
      language: "lt" as const,
      template: "classical" as const,
      round: null,
      results: false,
      ratingChange: true,
      localRating: false,
      byStartNumber: true,
      category: null,
      parts: ["standings", "colors"] as const,
    };
    expect(printPath(4, "report", options)).toBe(
      "/print/tournaments/4/report?lang=lt&rating=1&order=start&parts=standings%2Ccolors",
    );
    expect(parseParts("colors,allPairings,playerList,nonsense")).toEqual([
      "playerList",
      "allPairings",
      "colors",
    ]);
    expect(parseParts(null)).toEqual([
      "playerList",
      "allPairings",
      "standings",
      "crosstable",
      "colors",
    ]);
    expect(parseParts("")).toEqual([]);
  });

  it("falls back to the app's language and the latest round", () => {
    const search = new URLSearchParams("lang=de&round=abc");
    expect(parsePrintOptions(search, "lt")).toEqual({
      language: "lt",
      template: "classical",
      round: null,
      results: false,
      ratingChange: false,
      localRating: false,
      byStartNumber: false,
      category: null,
      parts: [...REPORT_PARTS],
    });
    expect(parsePrintOptions(new URLSearchParams("round=0"), "en").round).toBeNull();
  });
});

describe("result slips", () => {
  it("puts four slips on a sheet, the last sheet partly empty", () => {
    const boards = Array.from({ length: 9 }, (_, i) => i + 1);
    const pages = chunk(boards, SLIPS_PER_PAGE);
    expect(pages).toEqual([[1, 2, 3, 4], [5, 6, 7, 8], [9]]);
    expect(chunk([], SLIPS_PER_PAGE)).toEqual([]);
  });
});

describe("crosstable page", () => {
  it("turns landscape when the result columns don't fit upright", () => {
    expect(crosstableNeedsLandscape(10, 1)).toBe(false);
    expect(crosstableNeedsLandscape(12, 1)).toBe(false);
    expect(crosstableNeedsLandscape(13, 1)).toBe(true);
    // The 8-player double round-robin has 16 result columns.
    expect(crosstableNeedsLandscape(8, 2)).toBe(true);
    expect(crosstableNeedsLandscape(6, 2)).toBe(false);
  });
});

describe("pairings results", () => {
  const draw = { result: "draw", decidedByWithdrawal: false };
  const forfeit = { result: "whiteForfeitWin", decidedByWithdrawal: true };
  const empty = { result: null, decidedByWithdrawal: false };

  it("leaves results blank on a sheet to post before the round", () => {
    expect(showsResult(draw, false)).toBe(false);
    expect(showsResult(empty, false)).toBe(false);
  });

  it("still shows forfeits known in advance", () => {
    expect(showsResult(forfeit, false)).toBe(true);
  });

  it("shows entered results on a sheet printed after the round", () => {
    expect(showsResult(draw, true)).toBe(true);
    expect(showsResult(empty, true)).toBe(false);
  });
});

describe("print language", () => {
  it("prints in English while the app stays in Lithuanian", async () => {
    await i18n.changeLanguage("lt");
    const en = { t: i18n.getFixedT("en"), locale: INTL_LOCALE.en };
    const lt = { t: i18n.getFixedT("lt"), locale: INTL_LOCALE.lt };
    expect(afterRoundTitle("standings", 3, 7, en)).toBe("Standings after round 3");
    expect(afterRoundTitle("standings", 3, 7, lt)).toBe("Turnyrinė lentelė po 3 rato");
    expect(afterRoundTitle("crosstable", 7, 7, en)).toBe("Final crosstable");
    expect(afterRoundTitle("standings", 0, 7, en)).toBe("Standings before round 1");
    expect(i18n.language).toBe("lt");
    expect(i18n.t("print.kinds.slips")).toBe("Rezultatų lapeliai");
  });
});
