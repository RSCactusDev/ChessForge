import { describe, expect, it } from "vitest";
import type { CrossGame, RoundCell } from "@/lib/bindings";
import i18next from "@/lib/i18n";
import { formatPlace, formatQuarterPoints } from "@/lib/score";
import en from "@/locales/en.json";
import lt from "@/locales/lt.json";
import { TIEBREAKS } from "./lib";
import {
  absenceRounds,
  cellSlots,
  colorSymbol,
  crossSymbol,
  formatTiebreak,
  medalFor,
  roundCellText,
  tiebreakKey,
  unpairedNote,
} from "./standings";

const game = (round: number, points: number, forfeit = false): CrossGame => ({
  round,
  color: "white",
  points,
  forfeit,
  checkers: false,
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
    // Chess + checkers: a checkers game gets the mark.
    expect(crossSymbol({ ...game(1, 1), checkers: true }, "š")).toBe("½š");
    expect(crossSymbol({ ...game(1, 2, true), checkers: true }, "š")).toBe("+š");
    expect(crossSymbol(game(1, 2), "š")).toBe("1");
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

describe("crosstable notes", () => {
  it("lists byes, ½-point byes and absences after the name", () => {
    const enT = i18next.getFixedT("en");
    const ltT = i18next.getFixedT("lt");
    const absences = [
      { round: 3, kind: "halfPointBye" as const },
      { round: 5, kind: "zeroPointBye" as const },
      { round: 6, kind: "halfPointBye" as const },
    ];
    expect(absenceRounds(absences, "halfPointBye")).toEqual([3, 6]);
    expect(unpairedNote(enT, "standings", [2], absences)).toBe(
      "Bye: round 2; ½-point bye: round 3, 6; Absent: round 5",
    );
    expect(unpairedNote(ltT, "print", [], absences)).toBe("½: 3, 6; nedalyvavo: 5");
    expect(unpairedNote(enT, "print", [], [])).toBe("");
  });
});

describe("colors table", () => {
  it("shows each round's color as a symbol", () => {
    expect(
      ["white", "black", "bye", "halfPointBye", "zeroPointBye", "none"].map((c) =>
        colorSymbol(c as never),
      ),
    ).toEqual(["○", "●", "+", "½", "0", "–"]);
  });

  it("has the view name and column letters in both languages", () => {
    expect(en.standings.view.colors).toBe("Colors");
    expect(lt.standings.view.colors).toBe("Spalvos");
    // Lithuanian letters: B = baltieji (White), J = juodieji (Black).
    expect([lt.standings.colors.whites, lt.standings.colors.blacks]).toEqual(["B", "J"]);
    expect([en.standings.colors.whites, en.standings.colors.blacks]).toEqual(["W", "B"]);
  });
});

describe("Swiss crosstable cells", () => {
  const cell = (c: Partial<RoundCell>): RoundCell => ({
    round: 1,
    kind: "game",
    opponent: null,
    color: null,
    points: 0,
    checkers: false,
    ...c,
  });
  const enT = i18next.getFixedT("en");
  const ltT = i18next.getFixedT("lt");

  it("shows opponent row, color and result", () => {
    const won = cell({ opponent: 12, color: "white", points: 2 });
    expect(roundCellText(enT, won)).toBe("12w1");
    expect(roundCellText(ltT, won)).toBe("12b1");
    const drew = cell({ opponent: 5, color: "black", points: 1 });
    expect(roundCellText(enT, drew)).toBe("5b½");
    expect(roundCellText(ltT, drew)).toBe("5j½");
  });

  it("shows forfeits as + / - and byes and absences without an opponent", () => {
    expect(
      roundCellText(enT, cell({ kind: "forfeit", opponent: 7, color: "white", points: 2 })),
    ).toBe("7w+");
    expect(
      roundCellText(enT, cell({ kind: "forfeit", opponent: 7, color: "black", points: 0 })),
    ).toBe("7b-");
    expect(roundCellText(enT, cell({ kind: "pairingBye", points: 2 }))).toBe("bye 1");
    expect(roundCellText(ltT, cell({ kind: "pairingBye", points: 2 }))).toBe("l. r. 1");
    expect(roundCellText(enT, cell({ kind: "halfPointBye", points: 1 }))).toBe("–½");
    expect(roundCellText(enT, cell({ kind: "zeroPointBye", points: 0 }))).toBe("–0");
    expect(roundCellText(enT, cell({ kind: "notPaired" }))).toBe("");
  });
});

describe("tiebreak key", () => {
  it("explains each tiebreak column in the language, in the tournament's order", () => {
    const enT = i18next.getFixedT("en");
    const ltT = i18next.getFixedT("lt");
    const tbs = ["directEncounter", "sonnebornBerger", "wins", "koya"] as const;
    expect(tiebreakKey(ltT, tbs)).toBe(
      "DE – Tarpusavio susitikimas · SB – Sonneborno-Bergerio koeficientas · WIN – Pergalių skaičius · KS – Koya sistema",
    );
    expect(tiebreakKey(enT, ["buchholzCut1"])).toBe("BH-C1 – Buchholz Cut-1");
    expect(tiebreakKey(enT, [])).toBe("");
  });
});

describe("medalFor", () => {
  it("gives gold, silver and bronze to the first three places only", () => {
    expect([1, 2, 3, 4, 10].map(medalFor)).toEqual(["🥇", "🥈", "🥉", null, null]);
  });
});
