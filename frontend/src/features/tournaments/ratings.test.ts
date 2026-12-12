import { describe, expect, it } from "vitest";
import type { RatingReport_Serialize as RatingReport } from "@/lib/bindings";
import { formatChange, formatHundredths, parseKFactor, unconfirmedKCount } from "./ratings";

/** Intl may use U+2212 or a hyphen for minus, and thin spaces; compare loosely. */
const plain = (text: string) => text.replace(/−/g, "-").replace(/\s/g, "");

describe("rating numbers", () => {
  it("shows whole changes with a sign", () => {
    expect(formatChange(12, "en-GB")).toBe("+12");
    expect(plain(formatChange(-5, "en-GB"))).toBe("-5");
    expect(formatChange(0, "en-GB")).toBe("0");
  });

  it("shows hundredths with two decimals in the current language", () => {
    expect(formatHundredths(430, "en-GB", true)).toBe("+4.30");
    expect(formatHundredths(430, "lt-LT", true)).toBe("+4,30");
    expect(plain(formatHundredths(-1234, "lt-LT", true))).toBe("-12,34");
    expect(formatHundredths(175, "en-GB")).toBe("1.75");
    expect(formatHundredths(0, "en-GB", true)).toBe("0.00");
  });
});

describe("K-factor input", () => {
  it("accepts whole numbers from 1 to 40", () => {
    expect(parseKFactor("20")).toBe(20);
    expect(parseKFactor(" 1 ")).toBe(1);
    expect(parseKFactor("40")).toBe(40);
  });

  it("rejects anything else", () => {
    for (const text of ["", "0", "41", "15.5", "-10", "abc", "100"]) {
      expect(parseKFactor(text), text).toBeNull();
    }
  });
});

function report(rating: number | null, kConfirmed: boolean): RatingReport {
  return {
    player: 1,
    rating,
    usesStandardRating: false,
    kFactor: rating === null ? null : 20,
    kFactorBeforeCap: rating === null ? null : 20,
    suggestedKFactor: rating === null ? null : 20,
    kConfirmed,
    games: [],
    score: 0,
    expected: 0,
    change: rating === null ? null : 0,
    performance: null,
  };
}

describe("unconfirmed K-factors", () => {
  it("counts rated players only", () => {
    expect(unconfirmedKCount([report(2000, false), report(1800, true), report(null, false)])).toBe(
      1,
    );
    expect(unconfirmedKCount([])).toBe(0);
  });
});
