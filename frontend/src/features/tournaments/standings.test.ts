import { describe, expect, it } from "vitest";
import type { CrossGame } from "@/lib/bindings";
import { formatPlace, formatQuarterPoints } from "@/lib/score";
import en from "@/locales/en.json";
import lt from "@/locales/lt.json";
import { TIEBREAKS } from "./lib";
import { cellSlots, colorSymbol, crossSymbol, formatTiebreak } from "./standings";

const game = (round: number, points: number, forfeit = false): CrossGame => ({
  round,
  color: "white",
  points,
  forfeit,
});

describe("standings formatting", () => {
  it("shows quarter-points with ¼ ½ ¾", () => {
    expect(formatQuarterPoints(0)).toBe("0");
    expect(formatQuarterPoints(1)).toBe("¼");
    expect(formatQuarterPoints(2)).toBe("½");
    expect(formatQuarterPoints(12)).toBe("3");
    expect(formatQuarterPoints(259)).toBe("64¾");
  });

  it("shows shared places as a range", () => {
    expect(formatPlace(1, 1)).toBe("1");
    expect(formatPlace(3, 4)).toBe("3–4");
  });

  it("shows each tiebreak in its unit, and nothing when it doesn't apply", () => {
    expect(formatTiebreak({ unit: "points", value: 7 })).toBe("3½");
    expect(formatTiebreak({ unit: "quarterPoints", value: 23 })).toBe("5¾");
    expect(formatTiebreak({ unit: "count", value: 4 })).toBe("4");
    expect(formatTiebreak(null)).toBe("");
  });

  it("has a short code and a full name for every tiebreak in both languages", () => {
    for (const tb of TIEBREAKS) {
      for (const locale of [en, lt]) {
        expect(locale.standings.tiebreakShort[tb]).toBeTruthy();
        expect(locale.tournaments.tiebreak[tb]).toBeTruthy();
      }
    }
  });
});

describe("crosstable cells", () => {
  it("shows results, with + and - for forfeits", () => {
    expect(crossSymbol(game(1, 2))).toBe("1");
    expect(crossSymbol(game(1, 1))).toBe("½");
    expect(crossSymbol(game(1, 0))).toBe("0");
    expect(crossSymbol(game(1, 2, true))).toBe("+");
    expect(crossSymbol(game(1, 0, true))).toBe("-");
  });

  it("places double round-robin games in their cycle's slot", () => {
    // 4 players: 3 rounds per cycle.
    expect(cellSlots([game(2, 2), game(5, 0)], 2, 3)).toEqual([game(2, 2), game(5, 0)]);
    // A game goes to the slot of its cycle, not the first free one.
    expect(cellSlots([game(4, 1)], 2, 3)).toEqual([null, game(4, 1)]);
    expect(cellSlots([], 2, 3)).toEqual([null, null]);
    expect(cellSlots([game(3, 2)], 1, 3)).toEqual([game(3, 2)]);
  });
});

describe("colors table", () => {
  it("shows each round's color as a symbol", () => {
    expect(["white", "black", "bye", "none"].map((c) => colorSymbol(c as never))).toEqual([
      "○",
      "●",
      "+",
      "–",
    ]);
  });

  it("has the view name and column letters in both languages", () => {
    expect(en.standings.view.colors).toBe("Colors");
    expect(lt.standings.view.colors).toBe("Spalvos");
    // Lithuanian letters: B = baltieji (White), J = juodieji (Black).
    expect([lt.standings.colors.whites, lt.standings.colors.blacks]).toEqual(["B", "J"]);
    expect([en.standings.colors.whites, en.standings.colors.blacks]).toEqual(["W", "B"]);
  });
});
