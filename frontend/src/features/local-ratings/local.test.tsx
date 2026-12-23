import { writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { renderToBuffer } from "@react-pdf/renderer";
import { describe, expect, it } from "vitest";
import { registerPdfFonts } from "@/components/print/pdf/fonts";
import type {
  LocalRating_Serialize as LocalRating,
  LocalRatings_Serialize as LocalRatings,
} from "@/lib/bindings";
import { formatDay } from "@/lib/formatDay";
import i18n from "@/lib/i18n";
import { INTL_LOCALE } from "@/lib/language";
import {
  lastChange,
  localRatingByPlayer,
  localRatingShown,
  localStandings,
  parseRating,
  reportsByTimeControl,
} from "./lib";
import { LocalRatingsPdf } from "./print/LocalRatingsPdf";
import { localPrintPath, parseLocalPrintOptions } from "./print/lib";

const font = (file: string) =>
  resolve(process.cwd(), "node_modules/@expo-google-fonts/noto-sans", file);
registerPdfFonts({
  regular: font("400Regular/NotoSans_400Regular.ttf"),
  bold: font("700Bold/NotoSans_700Bold.ttf"),
});

const report = (before: number, change: number) => ({
  player: 1,
  playerId: 1,
  timeControl: "standard" as const,
  before,
  first: false,
  startFromFide: true,
  gamesBefore: 10,
  kFactor: 20,
  kFactorBeforeCap: 20,
  games: [{ round: 1, opponent: 2, opponentRating: 1500, score: 2, expected: 50, change: 1000 }],
  score: 2,
  expected: 50,
  change,
  after: before + change,
  performance: 1900,
});
const line = (player: number, rating: number, changes: number[]): LocalRating => ({
  player,
  surname: player === 1 ? "Šarkė" : "Žukauskas",
  firstName: player === 1 ? "Rūta" : "Ąžuolas",
  timeControl: "standard",
  rating,
  start: 1200,
  startFromFide: player === 1,
  games: changes.length,
  history: changes.map((c, i) => ({
    tournament: i + 1,
    name: `Taurė ${i + 1} – ąčęėįšųūž`,
    endDate: `2026-0${i + 1}-15`,
    report: report(1200, c),
  })),
});
const ratings: LocalRatings = {
  standard: [line(1, 1234, [10, 24]), line(2, 1190, [-10])],
  rapid: [],
  checkers: [],
  chess960: [],
  blitz: [line(2, 1300, [])],
};

describe("local ratings", () => {
  it("accepts only whole ratings from 1 to 3500", () => {
    expect(parseRating(" 1200 ")).toBe(1200);
    expect(parseRating("3500")).toBe(3500);
    for (const bad of ["", "0", "3501", "12.5", "1 200", "abc", "-5"]) {
      expect(parseRating(bad)).toBeNull();
    }
  });

  it("takes the last change from the latest tournament", () => {
    expect(lastChange(line(1, 1234, [10, 24]))).toBe(24);
    expect(lastChange(line(2, 1300, []))).toBeNull();
  });

  it("looks up each player's rating in one time control", () => {
    const standard = localRatingByPlayer(ratings, "standard");
    expect(standard.get(1)).toBe(1234);
    expect(standard.get(2)).toBe(1190);
    expect(localRatingByPlayer(ratings, "rapid").size).toBe(0);
    expect(localRatingByPlayer(ratings, "blitz").get(2)).toBe(1300);
  });

  it("offers local ratings only in the final standings of a finished, locally rated event", () => {
    const base = { finished: true, ratedLocally: true, afterRound: null, roundCount: 7 };
    expect(localRatingShown(base)).toBe(true);
    expect(localRatingShown({ ...base, afterRound: 7 })).toBe(true);
    expect(localRatingShown({ ...base, afterRound: 5 })).toBe(false);
    expect(localRatingShown({ ...base, finished: false })).toBe(false);
    expect(localRatingShown({ ...base, ratedLocally: false })).toBe(false);
  });

  it("shows chess changes in a chess + checkers tournament's standings", () => {
    const chess = report(1500, -12);
    const checkers = { ...report(1300, 20), timeControl: "checkers" as const };
    expect(localStandings([checkers, chess]).get(1)).toEqual({ after: 1488, change: -12 });
    expect(localStandings([checkers]).get(1)).toEqual({ after: 1320, change: 20 });
    expect(reportsByTimeControl([chess, checkers]).map(([tc, r]) => [tc, r.length])).toEqual([
      ["standard", 1],
      ["checkers", 1],
    ]);
  });

  it("maps each entry to its local rating after the event and its change", () => {
    const map = localStandings([report(1500, -12)]);
    expect(map.get(1)).toEqual({ after: 1488, change: -12 });
    expect(map.get(2)).toBeUndefined();
  });

  it("formats an end date in the language, without a time zone shift", () => {
    expect(formatDay("2026-01-15", "en-GB")).toBe("15 Jan 2026");
    expect(formatDay("2026-12-31", "lt-LT")).toBe("2026-12-31");
  });

  it("links the printout with its options and reads them back", () => {
    const path = localPrintPath({ language: "en", timeControl: "rapid", history: true });
    expect(path).toBe("/print/local-ratings?lang=en&tc=rapid&history=1");
    const search = new URLSearchParams(path.split("?")[1]);
    expect(parseLocalPrintOptions(search, "lt")).toEqual({
      language: "en",
      timeControl: "rapid",
      history: true,
    });
    // Unknown values fall back to the app language and standard, without history.
    expect(parseLocalPrintOptions(new URLSearchParams("lang=xx&tc=bullet"), "lt")).toEqual({
      language: "lt",
      timeControl: "standard",
      history: false,
    });
  });

  it("renders a PDF with Lithuanian letters, in both languages, with and without history", async () => {
    for (const language of ["lt", "en"] as const) {
      const p = { t: i18n.getFixedT(language), locale: INTL_LOCALE[language] };
      for (const history of [false, true]) {
        const bytes = await renderToBuffer(
          <LocalRatingsPdf
            lines={ratings.standard}
            timeControl="standard"
            history={history}
            date="2026-12-12"
            clubStart={1200}
            p={p}
          />,
        );
        expect(bytes.subarray(0, 4).toString()).toBe("%PDF");
        if (process.env.LOCAL_PDF_OUT) {
          writeFileSync(`${process.env.LOCAL_PDF_OUT}-${language}-${history}.pdf`, bytes);
        }
      }
    }
  });
});
