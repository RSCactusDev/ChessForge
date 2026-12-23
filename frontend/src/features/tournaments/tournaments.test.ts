import { describe, expect, it } from "vitest";
import type { TournamentPlayer_Serialize as TournamentPlayer } from "@/lib/bindings";
import { compareNames, matchesWords } from "@/lib/names";
import {
  DEFAULT_TIEBREAKS,
  defaultTiebreaks,
  formatDateRange,
  invalidStartNumbers,
  moveItem,
  orderedPlayers,
  today,
  unusedTiebreaks,
} from "./lib";
import {
  defaultSettingsForm,
  type SettingsFormValues,
  settingsFieldOfError,
  settingsFormSchema,
  toSettingsInput,
} from "./schemas";

const valid: SettingsFormValues = {
  ...defaultSettingsForm(),
  name: "  Žiemos taurė  ",
  startDate: "2026-12-05",
  endDate: "2026-12-07",
};

function errorsOf(values: SettingsFormValues): Record<string, string> {
  const result = settingsFormSchema.safeParse(values);
  if (result.success) return {};
  return Object.fromEntries(result.error.issues.map((i) => [i.path.join("."), i.message]));
}

describe("settings form", () => {
  it("sends Chess960 positions only when the tournament plays Chess960", () => {
    const form = { ...valid, startPosition: 518 };
    const sent = (v: Partial<typeof form>) => toSettingsInput({ ...form, ...v }).chess960;
    expect(sent({ chess960: false, samePosition: true })).toBeNull();
    expect(sent({ chess960: true, samePosition: false })).toEqual({ samePosition: null });
    expect(sent({ chess960: true, samePosition: true })).toEqual({ samePosition: 518 });
    const accepted = (v: Partial<typeof form>) =>
      settingsFormSchema.safeParse({ ...form, ...v }).success;
    expect(accepted({ chess960: true, samePosition: true, startPosition: 960 })).toBe(false);
    expect(accepted({ chess960: true, samePosition: true, startPosition: 0 })).toBe(true);
  });

  it("accepts a valid tournament and trims text", () => {
    expect(errorsOf(valid)).toEqual({});
    const input = toSettingsInput(valid);
    expect(input.name).toBe("Žiemos taurė");
    expect(input.place).toBeNull();
    expect(input.timeControlText).toBeNull();
    expect(input.tiebreaks).toEqual(DEFAULT_TIEBREAKS);
  });

  it("needs a name", () => {
    expect(errorsOf({ ...valid, name: "   " })).toEqual({ name: "errors.nameEmpty" });
  });

  it("limits text to 200 characters (counting letters, not bytes)", () => {
    expect(errorsOf({ ...valid, place: "ž".repeat(200) })).toEqual({});
    expect(errorsOf({ ...valid, place: "ž".repeat(201) })).toEqual({
      place: "errors.textTooLong",
    });
  });

  it("rejects an end before the start; one-day events are fine", () => {
    expect(errorsOf({ ...valid, endDate: "2026-12-04" })).toEqual({
      endDate: "errors.endBeforeStart",
    });
    expect(errorsOf({ ...valid, endDate: "2026-12-05" })).toEqual({});
  });

  it("needs both dates", () => {
    expect(errorsOf({ ...valid, startDate: "" })).toHaveProperty("startDate");
  });

  it("rejects a tiebreak used twice; an empty list is fine", () => {
    expect(errorsOf({ ...valid, tiebreaks: ["wins", "koya", "wins"] })).toEqual({
      tiebreaks: "errors.duplicateTiebreak",
    });
    expect(errorsOf({ ...valid, tiebreaks: [] })).toEqual({});
  });

  it("maps Rust error codes to form fields", () => {
    expect(settingsFieldOfError("nameEmpty")).toBe("name");
    expect(settingsFieldOfError("endBeforeStart")).toBe("endDate");
    expect(settingsFieldOfError("duplicateTiebreak")).toBe("tiebreaks");
    expect(settingsFieldOfError("notDraft")).toBeNull();
  });
});

describe("tiebreak list", () => {
  it("moves items within bounds", () => {
    expect(moveItem(["a", "b", "c"], 2, -1)).toEqual(["a", "c", "b"]);
    expect(moveItem(["a", "b", "c"], 0, 1)).toEqual(["b", "a", "c"]);
    expect(moveItem(["a", "b", "c"], 0, -1)).toEqual(["a", "b", "c"]);
    expect(moveItem(["a", "b", "c"], 2, 1)).toEqual(["a", "b", "c"]);
  });

  it("offers only tiebreaks not yet used, so the list never has duplicates", () => {
    expect(unusedTiebreaks(DEFAULT_TIEBREAKS, "singleRoundRobin")).toEqual(["gamesWon"]);
    expect(unusedTiebreaks([], "doubleRoundRobin")).toHaveLength(5);
    let list = [...DEFAULT_TIEBREAKS];
    for (const tb of unusedTiebreaks(list, "singleRoundRobin")) list = [...list, tb];
    expect(new Set(list).size).toBe(list.length);
    expect(unusedTiebreaks(list, "singleRoundRobin")).toEqual([]);
  });

  it("offers Buchholz only for Swiss, which defaults to BH-C1, BH, SB, WIN", () => {
    expect(defaultTiebreaks("swissDutch")).toEqual([
      "buchholzCut1",
      "buchholz",
      "sonnebornBerger",
      "wins",
    ]);
    expect(defaultTiebreaks("singleRoundRobin")).toEqual(DEFAULT_TIEBREAKS);
    expect(unusedTiebreaks(defaultTiebreaks("swissDutch"), "swissDutch")).toEqual([
      "directEncounter",
      "gamesWon",
      "koya",
    ]);
    expect(unusedTiebreaks([], "swissDutch")).toHaveLength(7);
    expect(errorsOf({ ...valid, tiebreaks: ["buchholz"] })).toEqual({
      tiebreaks: "errors.buchholzOnlyInSwiss",
    });
  });
});

describe("start numbers typed by hand", () => {
  const numbers = (entries: [number, string][]) => invalidStartNumbers(new Map(entries));

  it("accepts 1 to n, each once", () => {
    expect(
      numbers([
        [10, "2"],
        [11, " 1 "],
        [12, "3"],
      ]),
    ).toEqual(new Set());
  });

  it("flags out-of-range, non-numbers and both entries of a duplicate", () => {
    expect(
      numbers([
        [10, "1"],
        [11, "4"],
        [12, "x"],
      ]),
    ).toEqual(new Set([11, 12]));
    expect(
      numbers([
        [10, "1"],
        [11, "1"],
        [12, "3"],
      ]),
    ).toEqual(new Set([10, 11]));
    expect(
      numbers([
        [10, ""],
        [11, "0"],
        [12, "1.5"],
      ]),
    ).toEqual(new Set([10, 11, 12]));
  });
});

function entry(id: number, surname: string, startNumber: number | null): TournamentPlayer {
  return {
    id,
    playerId: id,
    surname,
    firstName: "A",
    fideId: null,
    ratings: { standard: null, rapid: null, blitz: null },
    title: null,
    city: null,
    club: null,
    birthYear: null,
    sex: null,
    startNumber,
    kFactor: null,
  };
}

describe("entered players", () => {
  it("are listed by start number once assigned, otherwise by Lithuanian name order", () => {
    const names = (list: TournamentPlayer[]) => orderedPlayers(list).map((p) => p.surname);
    expect(
      names([entry(1, "Žukas", null), entry(2, "Čepas", null), entry(3, "Zabas", null)]),
    ).toEqual(["Čepas", "Zabas", "Žukas"]);
    expect(names([entry(1, "Žukas", 1), entry(2, "Čepas", 3), entry(3, "Zabas", 2)])).toEqual([
      "Žukas",
      "Zabas",
      "Čepas",
    ]);
  });
});

describe("shared name helpers", () => {
  it("sorts by Lithuanian collation", () => {
    expect(
      compareNames({ surname: "Šimkus", firstName: "A" }, { surname: "Sabas", firstName: "A" }),
    ).toBeGreaterThan(0);
  });

  it("searches ignoring case and accents", () => {
    expect(matchesWords(["Žemaitytė", "Ūla", 12345, null], "zemaityte ula")).toBe(true);
    expect(matchesWords(["Žemaitytė", "Ūla"], "petras")).toBe(false);
    expect(matchesWords(["x"], "  ")).toBe(true);
  });
});

describe("dates", () => {
  it("formats a range in the current language, without shifting the day", () => {
    // ICU decides the spacing around the dash.
    expect(formatDateRange("2026-12-05", "2026-12-07", "en-GB")).toMatch(/^5\s*–\s*7 Dec 2026$/);
    expect(formatDateRange("2026-12-05", "2026-12-05", "en-GB")).toBe("5 Dec 2026");
    expect(formatDateRange("2026-12-05", "2026-12-07", "lt-LT")).toMatch(/2026/);
  });

  it("gives today's local date as YYYY-MM-DD", () => {
    expect(today(new Date(2026, 0, 9))).toBe("2026-01-09");
  });
});
