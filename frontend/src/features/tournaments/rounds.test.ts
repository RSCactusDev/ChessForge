import { describe, expect, it } from "vitest";
import { formatPoints } from "@/lib/score";
import en from "@/locales/en.json";
import lt from "@/locales/lt.json";
import { NOTATION, RESULTS, resultForKey } from "./results";
import { correctionProblem, MAX_CORRECTION_REASON_LEN } from "./schemas";

describe("scores", () => {
  it("shows half-points as ½ in both languages", () => {
    expect(formatPoints(0)).toBe("0");
    expect(formatPoints(1)).toBe("½");
    expect(formatPoints(2)).toBe("1");
    expect(formatPoints(7)).toBe("3½");
    expect(formatPoints(26)).toBe("13");
  });
});

describe("results", () => {
  it("covers every result once, in standard notation", () => {
    expect(new Set(RESULTS).size).toBe(6);
    expect(RESULTS.map((r) => NOTATION[r])).toEqual(["1-0", "½-½", "0-1", "+/-", "-/+", "-/-"]);
  });

  it("has a spoken name for every result in both languages", () => {
    for (const r of RESULTS) {
      expect(en.rounds.result[r]).toBeTruthy();
      expect(lt.rounds.result[r]).toBeTruthy();
    }
  });

  it("maps keys to results", () => {
    expect(resultForKey("1")).toBe("whiteWin");
    expect(resultForKey("=")).toBe("draw");
    expect(resultForKey("5")).toBe("draw");
    expect(resultForKey("0")).toBe("blackWin");
    expect(resultForKey("+")).toBe("whiteForfeitWin");
    expect(resultForKey("-")).toBe("blackForfeitWin");
    expect(resultForKey("Backspace")).toBeNull();
    expect(resultForKey("Delete")).toBeNull();
    expect(resultForKey("2")).toBeUndefined();
    expect(resultForKey("Tab")).toBeUndefined();
  });
});

describe("corrections", () => {
  it("need a different result and a reason", () => {
    expect(correctionProblem("whiteWin", null, "Slip")).toBe("correctionUnchanged");
    expect(correctionProblem("whiteWin", "whiteWin", "Slip")).toBe("correctionUnchanged");
    expect(correctionProblem("whiteWin", "draw", "   ")).toBe("correctionReasonEmpty");
    expect(correctionProblem("whiteWin", "draw", "Wrong slip")).toBeNull();
  });

  it("limit the reason's length in characters", () => {
    expect(correctionProblem("draw", "blackWin", "ž".repeat(MAX_CORRECTION_REASON_LEN))).toBeNull();
    expect(correctionProblem("draw", "blackWin", "ž".repeat(MAX_CORRECTION_REASON_LEN + 1))).toBe(
      "correctionReasonTooLong",
    );
  });
});
