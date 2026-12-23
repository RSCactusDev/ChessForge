import { writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { renderToBuffer } from "@react-pdf/renderer";
import { describe, expect, it } from "vitest";
import { registerPdfFonts } from "@/components/print/pdf/fonts";
import type {
  ColorsSheet_Serialize as ColorsSheet,
  CrosstableSheet_Serialize as CrosstableSheet,
  PairingsSheet_Serialize as PairingsSheet,
  PlayerListSheet_Serialize as PlayerListSheet,
  PrintHeader_Serialize as PrintHeader,
  PrintPlayer_Serialize as PrintPlayer,
  ResultSlips_Serialize as ResultSlips,
  StandingsSheet_Serialize as StandingsSheet,
  StartPositionBoard,
} from "@/lib/bindings";
import { pdfFileName } from "@/lib/fileName";
import i18n from "@/lib/i18n";
import { INTL_LOCALE } from "@/lib/language";
import {
  AllPairingsPage,
  CrosstablePage,
  CrosstablePdf,
  PairingsPdf,
  SlipsPdf,
  StandingsPage,
  StandingsPdf,
} from "./documents";
import { ColorsPage, ColorsPdf, PlayerListPage, PlayerListPdf, ReportPdf } from "./report";

const font = (file: string) =>
  resolve(process.cwd(), "node_modules/@expo-google-fonts/noto-sans", file);
const nunito = (file: string) =>
  resolve(process.cwd(), "node_modules/@expo-google-fonts/nunito", file);
registerPdfFonts(
  {
    regular: font("400Regular/NotoSans_400Regular.ttf"),
    bold: font("700Bold/NotoSans_700Bold.ttf"),
  },
  {
    regular: nunito("400Regular/Nunito_400Regular.ttf"),
    bold: nunito("700Bold/Nunito_700Bold.ttf"),
  },
);

const lt = { t: i18n.getFixedT("lt"), locale: INTL_LOCALE.lt };
const en = { t: i18n.getFixedT("en"), locale: INTL_LOCALE.en };

const header: PrintHeader = {
  name: "Vilniaus žiemos taurė – ąčęėįšųūž",
  place: "Šiauliai",
  startDate: "2026-12-05",
  endDate: "2026-12-06",
  timeControl: "rapid",
  timeControlText: "15 min + 10 s",
  mixedGames: false,
  chess960: false,
};

const NAMES = [
  ["Žemaitytė", "Ūla"],
  ["Čiurlionis", "Ąžuolas"],
  ["Šėmė", "Įeva"],
  ["Ėrikas", "Jonas"],
  ["Petraitis", "Petras"],
  ["Kęstutis", "Ąžuolas"],
  ["Lukšytė", "Ųla"],
  ["Ąžuolaitis", "Darius"],
  ["Nėris", "Salomėja"],
  ["Būga", "Kazimieras"],
  ["Čepas", "Rimas"],
  ["Daukša", "Mikalojus"],
  ["Gimbutienė", "Marija"],
  ["Šimkus", "Stasys"],
] as const;
const players: PrintPlayer[] = NAMES.map(([surname, firstName], i) => ({
  id: (i + 1) * 10,
  startNumber: i + 1,
  title: i === 0 ? "WFM" : null,
  surname,
  firstName,
  rating: i === 3 ? null : 2100 - i * 25,
  checkersRating: null,
  city: null,
  club: null,
}));
const player = (n: number) => players[n - 1] as PrintPlayer;

/** Number of pages and whether the first page is landscape. */
function pages(pdf: Buffer) {
  const text = pdf.toString("latin1");
  const count = text.match(/\/Type \/Page\b(?!s)/g)?.length ?? 0;
  const box = text.match(/\/MediaBox \[0 0 ([\d.]+) ([\d.]+)\]/);
  return { count, landscape: box ? Number(box[1]) > Number(box[2]) : false };
}

/** Each page's orientation (true = landscape), in order. */
function orientations(pdf: Buffer): boolean[] {
  const boxes = pdf.toString("latin1").matchAll(/\/MediaBox \[0 0 ([\d.]+) ([\d.]+)\]/g);
  return [...boxes].map((m) => Number(m[1]) > Number(m[2]));
}

function expectPdf(pdf: Buffer) {
  expect(pdf.subarray(0, 5).toString()).toBe("%PDF-");
  // The font with the Lithuanian letters is embedded, not a built-in Helvetica.
  expect(pdf.toString("latin1")).toMatch(/\/BaseFont \/[A-Z]{6}\+NotoSans/);
}

describe("PDF printouts", () => {
  it("renders round pairings with a bye and absences", async () => {
    const sheet: PairingsSheet = {
      header,
      round: 3,
      roundCount: 13,
      status: "closed",
      boards: [
        {
          board: 1,
          white: player(1),
          whitePoints: 3,
          black: player(2),
          blackPoints: 4,
          result: "draw",
          notPlayed: false,
          decidedByWithdrawal: false,
          checkers: false,
        },
        {
          board: 2,
          white: player(3),
          whitePoints: 2,
          black: player(4),
          blackPoints: 0,
          result: "whiteForfeitWin",
          notPlayed: false,
          decidedByWithdrawal: true,
          checkers: false,
        },
      ],
      bye: { player: player(5), pointsBefore: 1, byePoints: 2 },
      absences: [
        { player: player(6), pointsBefore: 1, kind: "halfPointBye" },
        { player: player(7), pointsBefore: 0, kind: "zeroPointBye" },
      ],
      startPosition: null,
    };
    for (const p of [lt, en]) {
      const pdf = await renderToBuffer(<PairingsPdf sheet={sheet} withResults={false} p={p} />);
      expectPdf(pdf);
      expect(pages(pdf)).toEqual({ count: 1, landscape: false });
    }
  });

  it("puts nine slips on three sheets", async () => {
    const sheet: ResultSlips = {
      header,
      round: 1,
      slips: Array.from({ length: 9 }, (_, i) => ({
        board: i + 1,
        white: player(i + 1),
        black: player(14 - i),
        checkers: i === 1,
      })),
      startPosition: null,
    };
    const pdf = await renderToBuffer(<SlipsPdf sheet={sheet} p={lt} />);
    expectPdf(pdf);
    expect(pages(pdf).count).toBe(3);
  });

  it("draws the Chess960 board on the pairings, and its number on the slips", async () => {
    const startPosition: StartPositionBoard = {
      number: 0,
      backRank: ["bishop", "bishop", "queen", "knight", "knight", "rook", "king", "rook"],
      castling: {
        short: { kingFrom: 6, kingTo: 6, rookFrom: 7, rookTo: 5, mustBeEmpty: [5] },
        long: { kingFrom: 6, kingTo: 2, rookFrom: 5, rookTo: 3, mustBeEmpty: [2, 3, 4] },
      },
    };
    const chess960 = { ...header, chess960: true };
    const board = {
      board: 1,
      white: player(1),
      whitePoints: 0,
      black: player(2),
      blackPoints: 0,
      result: null,
      notPlayed: false,
      decidedByWithdrawal: false,
      checkers: false,
    };
    const pairings: PairingsSheet = {
      header: chess960,
      round: 1,
      roundCount: 5,
      status: "published",
      boards: [board],
      bye: null,
      absences: [],
      startPosition,
    };
    const slips: ResultSlips = { header: chess960, round: 1, slips: [board], startPosition };
    for (const p of [lt, en]) {
      const pdf = await renderToBuffer(<PairingsPdf sheet={pairings} withResults={false} p={p} />);
      expectPdf(pdf);
      expect(pages(pdf)).toEqual({ count: 1, landscape: false });
      expectPdf(await renderToBuffer(<SlipsPdf sheet={slips} p={p} />));
    }
  });

  it("renders standings with rating changes and annulled players", async () => {
    const sheet: StandingsSheet = {
      header,
      afterRound: 13,
      roundCount: 13,
      tiebreaks: ["directEncounter", "sonnebornBerger", "wins", "koya"],
      lines: players.slice(0, 13).map((pl, i) => ({
        place: i === 1 ? 1 : i + 1,
        placeTo: i < 2 ? 2 : i + 1,
        player: pl,
        points: 20 - i,
        tiebreaks: [
          null,
          { unit: "quarterPoints", value: 259 - i },
          { unit: "count", value: 6 },
          { unit: "points", value: 7 },
        ],
        withdrawn: i === 12,
        overall: null,
        ratingChange: pl.rating === null ? null : 12 - i * 3,
      })),
      category: null,
      annulled: [player(14)],
    };
    const pdf = await renderToBuffer(<StandingsPdf sheet={sheet} withRatingChange p={lt} />);
    expectPdf(pdf);
    expect(pages(pdf)).toEqual({ count: 1, landscape: false });
    // One category, with the overall places; and one without players.
    const category = { city: "Šiauliai", under: 16, sex: null };
    const lines = sheet.lines.slice(3, 6).map((l, i) => ({
      ...l,
      place: i + 1,
      placeTo: i + 1,
      overall: { place: l.place, placeTo: l.placeTo },
    }));
    for (const shown of [lines, []]) {
      const filtered = await renderToBuffer(
        <StandingsPdf
          sheet={{ ...sheet, category, lines: shown, annulled: [] }}
          withRatingChange
          p={lt}
        />,
      );
      expectPdf(filtered);
      expect(pages(filtered)).toEqual({ count: 1, landscape: false });
    }
    // With the local rating columns too (one player without local games).
    const local = new Map(
      sheet.lines
        .slice(1)
        .map((l, i) => [l.player.id, { after: 1500 - i * 20, change: 8 - i * 3 }]),
    );
    const withLocal = await renderToBuffer(
      <StandingsPdf sheet={sheet} withRatingChange localRatings={local} p={lt} />,
    );
    expectPdf(withLocal);
    expect(pages(withLocal)).toEqual({ count: 1, landscape: false });
    if (process.env.STANDINGS_PDF_OUT) writeFileSync(process.env.STANDINGS_PDF_OUT, withLocal);
  });

  it("turns a wide crosstable landscape", async () => {
    const lines = players.slice(0, 8).map((pl, r) => ({
      place: r + 1,
      placeTo: r + 1,
      player: pl,
      cells: players.slice(0, 8).map((_, c) =>
        c === r
          ? [null, null]
          : [
              { round: 1 + c, color: "white" as const, points: 2, forfeit: false, checkers: false },
              {
                round: 8 + c,
                color: "black" as const,
                points: 1,
                forfeit: c === 7,
                checkers: false,
              },
            ],
      ),
      points: 20 - r,
      tiebreaks: [null],
      byes: r === 0 ? [4] : [],
      absences: r === 1 ? [{ round: 5, kind: "halfPointBye" as const }] : [],
      rounds: [],
    }));
    const sheet: CrosstableSheet = {
      header,
      afterRound: 14,
      roundCount: 14,
      gamesPerPair: 2,
      swiss: false,
      tiebreaks: ["directEncounter"],
      lines,
      annulled: [],
    };
    const pdf = await renderToBuffer(<CrosstablePdf sheet={sheet} p={en} />);
    expectPdf(pdf);
    expect(pages(pdf)).toEqual({ count: 1, landscape: true });

    const narrow = { ...sheet, gamesPerPair: 1, lines: lines.slice(0, 6) };
    const portrait = await renderToBuffer(<CrosstablePdf sheet={narrow} p={en} />);
    expect(pages(portrait).landscape).toBe(false);
  });

  it("prints a Swiss crosstable round by round, landscape above 7 rounds", async () => {
    const swissLines = (rounds: number) =>
      players.slice(0, 10).map((pl, r) => ({
        place: r + 1,
        placeTo: r + 1,
        player: pl,
        cells: [],
        points: 2 * rounds - r,
        tiebreaks: [{ unit: "points" as const, value: 30 - r }],
        byes: [],
        absences: [],
        rounds: Array.from({ length: rounds }, (_, i) =>
          r === 9 && i === 0
            ? {
                round: 1,
                kind: "pairingBye" as const,
                opponent: null,
                color: null,
                points: 2,
                checkers: false,
              }
            : {
                round: i + 1,
                kind: (i === 2 ? "forfeit" : "game") as "forfeit" | "game",
                opponent: ((r + i + 1) % 9) + 1,
                color: (i + r) % 2 === 0 ? ("white" as const) : ("black" as const),
                points: (i + r) % 3,
                checkers: i === 4,
              },
        ),
      }));
    const sheet: CrosstableSheet = {
      header,
      afterRound: 9,
      roundCount: 9,
      gamesPerPair: 1,
      swiss: true,
      tiebreaks: ["buchholzCut1"],
      lines: swissLines(9),
      annulled: [],
    };
    const wide = await renderToBuffer(<CrosstablePdf sheet={sheet} p={lt} />);
    expectPdf(wide);
    expect(pages(wide)).toEqual({ count: 1, landscape: true });
    const short = { ...sheet, afterRound: 5, lines: swissLines(5) };
    const portrait = await renderToBuffer(<CrosstablePdf sheet={short} p={en} />);
    expect(pages(portrait)).toEqual({ count: 1, landscape: false });
  });
});

describe("PDF file names", () => {
  it("joins the parts and keeps Lithuanian letters", () => {
    expect(pdfFileName(["Vilniaus taurė", "Rato poros", "3 ratas"])).toBe(
      "Vilniaus taurė - Rato poros - 3 ratas.pdf",
    );
  });

  it("replaces characters files can't have", () => {
    expect(pdfFileName(['A/B: "C"?', " Final  standings "])).toBe(
      "A-B- -C-- - Final standings.pdf",
    );
    expect(pdfFileName(["", "  "])).toBe("Duelio.pdf");
  });

  it("puts the player list, standings, crosstable and colors in one file", async () => {
    const playerList: PlayerListSheet = {
      header,
      lines: players.map((pl, i) => ({
        player: {
          ...pl,
          city: i % 2 === 0 ? "Šiauliai" : null,
          club: i % 2 === 0 ? "„Šachmatų žirgas“" : null,
        },
        fideId: i === 3 ? null : 12881163 + i,
        birthYear: 1990 + i,
        withdrawn:
          i === 12
            ? { fromRound: 9, annulled: false }
            : i === 13
              ? { fromRound: 3, annulled: true }
              : null,
      })),
    };
    const colorOf = (r: number, round: number) =>
      (r + round) % 2 === 0 ? ("white" as const) : ("black" as const);
    const colors: ColorsSheet = {
      header,
      rounds: 13,
      cycle: 0,
      lines: players.slice(0, 13).map((pl, r) => ({
        player: pl,
        cells: Array.from({ length: 13 }, (_, i) => ({
          round: i + 1,
          color: i === r ? ("bye" as const) : r === 4 && i < 3 ? ("white" as const) : colorOf(r, i),
          forfeit: r === 2 && i === 5,
          checkers: false,
          inLongRun: r === 4 && i < 3,
        })),
        whites: 6,
        blacks: 6,
      })),
    };
    const standings: StandingsSheet = {
      header,
      afterRound: 13,
      roundCount: 13,
      tiebreaks: ["sonnebornBerger"],
      lines: players.slice(0, 13).map((pl, i) => ({
        place: i + 1,
        overall: null,
        placeTo: i + 1,
        player: pl,
        points: 20 - i,
        tiebreaks: [{ unit: "quarterPoints", value: 200 - i }],
        withdrawn: false,
        ratingChange: null,
      })),
      category: null,
      annulled: [],
    };
    const wide: CrosstableSheet = {
      header,
      afterRound: 13,
      roundCount: 13,
      gamesPerPair: 1,
      swiss: false,
      tiebreaks: [],
      lines: players.slice(0, 14).map((pl, r) => ({
        place: r + 1,
        placeTo: r + 1,
        player: pl,
        cells: players
          .slice(0, 14)
          .map((_, c) => [
            c === r
              ? null
              : { round: 1 + c, color: colorOf(r, c), points: 2, forfeit: false, checkers: false },
          ]),
        points: 20 - r,
        tiebreaks: [],
        byes: [],
        absences: [],
        rounds: [],
      })),
      annulled: [],
    };
    const results = ["whiteWin", "draw", "blackWin", "whiteForfeitWin"] as const;
    const allPairings: PairingsSheet[] = Array.from({ length: 13 }, (_, r) => ({
      header,
      round: r + 1,
      roundCount: 13,
      status: r < 12 ? ("closed" as const) : ("published" as const),
      boards: Array.from({ length: 7 }, (_, b) => ({
        board: b + 1,
        white: player(((b + r) % 14) + 1),
        whitePoints: b,
        black: player(((13 - b + r) % 14) + 1),
        blackPoints: b,
        result: r === 12 && b > 3 ? null : (results[(b + r) % 4] ?? null),
        notPlayed: false,
        decidedByWithdrawal: false,
        checkers: false,
      })),
      bye: null,
      absences: [],
      startPosition: null,
    }));
    for (const p of [lt, en]) {
      const single = await renderToBuffer(<PlayerListPdf sheet={playerList} p={p} />);
      expectPdf(single);
      expect(pages(single)).toEqual({ count: 1, landscape: false });
      expectPdf(await renderToBuffer(<ColorsPdf sheet={colors} p={p} />));

      const report = await renderToBuffer(
        <ReportPdf name={header.name} p={p}>
          <PlayerListPage sheet={playerList} p={p} />
          <AllPairingsPage sheets={allPairings} p={p} />
          <StandingsPage sheet={standings} withRatingChange={false} p={p} />
          <CrosstablePage sheet={wide} p={p} />
          <ColorsPage sheet={colors} p={p} />
        </ReportPdf>,
      );
      expectPdf(report);
      // The 13 rounds take several pages; only the wide crosstable is landscape.
      const pageOrientations = orientations(report);
      expect(pageOrientations.length).toBeGreaterThan(5);
      expect(pageOrientations.filter(Boolean)).toHaveLength(1);
      expect(pageOrientations.at(-2)).toBe(true);
      if (process.env.REPORT_PDF_OUT && p === lt) writeFileSync(process.env.REPORT_PDF_OUT, report);
    }

    // The same report in the modern and charming templates (medals, trophy, Nunito).
    for (const template of ["modern", "charming"] as const) {
      const p = { ...lt, template };
      const report = await renderToBuffer(
        <ReportPdf name={header.name} p={p}>
          <PlayerListPage sheet={playerList} p={p} />
          <AllPairingsPage sheets={allPairings} p={p} />
          <StandingsPage sheet={standings} withRatingChange={false} p={p} />
          <CrosstablePage sheet={wide} p={p} />
          <ColorsPage sheet={colors} p={p} />
        </ReportPdf>,
      );
      expect(report.subarray(0, 5).toString()).toBe("%PDF-");
      expect(orientations(report).filter(Boolean)).toHaveLength(1);
      const text = report.toString("latin1");
      if (template === "charming") expect(text).toMatch(/\/BaseFont \/[A-Z]{6}\+Nunito/);
      else expect(text).not.toMatch(/Nunito/);
      const dir = process.env.TEMPLATE_PDF_DIR;
      if (dir) writeFileSync(`${dir}/${template}.pdf`, report);
    }
  });
});
