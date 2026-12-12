import { writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { renderToBuffer } from "@react-pdf/renderer";
import { describe, expect, it } from "vitest";
import { registerPdfFonts } from "@/components/print/pdf/fonts";
import type {
  CrosstableSheet_Serialize as CrosstableSheet,
  PairingsSheet_Serialize as PairingsSheet,
  PrintHeader_Serialize as PrintHeader,
  PrintPlayer_Serialize as PrintPlayer,
  ResultSlips_Serialize as ResultSlips,
  StandingsSheet_Serialize as StandingsSheet,
} from "@/lib/bindings";
import { pdfFileName } from "@/lib/fileName";
import i18n from "@/lib/i18n";
import { INTL_LOCALE } from "@/lib/language";
import { CrosstablePdf, PairingsPdf, SlipsPdf, StandingsPdf } from "./documents";

const font = (file: string) =>
  resolve(process.cwd(), "node_modules/@expo-google-fonts/noto-sans", file);
registerPdfFonts({
  regular: font("400Regular/NotoSans_400Regular.ttf"),
  bold: font("700Bold/NotoSans_700Bold.ttf"),
});

const lt = { t: i18n.getFixedT("lt"), locale: INTL_LOCALE.lt };
const en = { t: i18n.getFixedT("en"), locale: INTL_LOCALE.en };

const header: PrintHeader = {
  name: "Vilniaus žiemos taurė – ąčęėįšųūž",
  place: "Šiauliai",
  startDate: "2026-12-05",
  endDate: "2026-12-06",
  timeControl: "rapid",
  timeControlText: "15 min + 10 s",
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
        },
      ],
      bye: { player: player(5), pointsBefore: 1, byePoints: 2 },
      absences: [
        { player: player(6), pointsBefore: 1, kind: "halfPointBye" },
        { player: player(7), pointsBefore: 0, kind: "zeroPointBye" },
      ],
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
      })),
    };
    const pdf = await renderToBuffer(<SlipsPdf sheet={sheet} p={lt} />);
    expectPdf(pdf);
    expect(pages(pdf).count).toBe(3);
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
        ratingChange: pl.rating === null ? null : 12 - i * 3,
      })),
      annulled: [player(14)],
    };
    const pdf = await renderToBuffer(<StandingsPdf sheet={sheet} withRatingChange p={lt} />);
    expectPdf(pdf);
    expect(pages(pdf)).toEqual({ count: 1, landscape: false });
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
              { round: 1 + c, color: "white" as const, points: 2, forfeit: false },
              { round: 8 + c, color: "black" as const, points: 1, forfeit: c === 7 },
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
              }
            : {
                round: i + 1,
                kind: (i === 2 ? "forfeit" : "game") as "forfeit" | "game",
                opponent: ((r + i + 1) % 9) + 1,
                color: (i + r) % 2 === 0 ? ("white" as const) : ("black" as const),
                points: (i + r) % 3,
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
    expect(pdfFileName(["", "  "])).toBe("ChessForge.pdf");
  });
});
