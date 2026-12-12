import { writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { renderToBuffer } from "@react-pdf/renderer";
import { describe, expect, it } from "vitest";
import { registerPdfFonts } from "@/components/print/pdf/fonts";
import type { MarathonSettings, MarathonStandings } from "@/lib/bindings";
import i18n from "@/lib/i18n";
import { INTL_LOCALE } from "@/lib/language";
import { marathonNeedsLandscape, marathonPrintPath, stageColumnWidth, stageStatus } from "./lib";
import { MarathonPdf } from "./MarathonPdf";

const font = (file: string) =>
  resolve(process.cwd(), "node_modules/@expo-google-fonts/noto-sans", file);
registerPdfFonts({
  regular: font("400Regular/NotoSans_400Regular.ttf"),
  bold: font("700Bold/NotoSans_700Bold.ttf"),
});

const lt = { t: i18n.getFixedT("lt"), locale: INTL_LOCALE.lt };
const en = { t: i18n.getFixedT("en"), locale: INTL_LOCALE.en };

const settings: MarathonSettings = {
  name: "Žiemos maratonas – ąčęėįšųūž",
  scoring: "placePoints",
  placePoints: [25, 20, 16, 13],
};
const stage = (tournament: number, afterRound: number, counted = true) => ({
  tournament,
  name: `${tournament} etapas – Šiauliai`,
  counted,
  afterRound,
  roundCount: 7,
});
const standings: MarathonStandings = {
  stages: [stage(1, 7), stage(2, 3), stage(3, 0, false)],
  rows: [
    {
      player: 1,
      surname: "Šarkė",
      firstName: "Rūta",
      place: 1,
      placeTo: 1,
      total: 95,
      stages: [
        { points: 12, place: 1, placeTo: 1, score: 50 },
        { points: 5, place: 1, placeTo: 2, score: 45 },
        null,
      ],
      best: 50,
      placeSum: 2,
    },
    {
      player: 2,
      surname: "Žukauskas",
      firstName: "Ąžuolas",
      place: 2,
      placeTo: 3,
      total: 36,
      stages: [null, { points: 4, place: 3, placeTo: 3, score: 36 }, null],
      best: 36,
      placeSum: 8,
    },
  ],
};

describe("marathon printout", () => {
  it("names each stage's progress in the chosen language", () => {
    expect(stageStatus(stage(1, 7), lt)).toBe("baigtas");
    expect(stageStatus(stage(2, 3), en)).toBe("after round 3 of 7");
    expect(stageStatus(stage(3, 0, false), en)).toBe("not counted yet");
  });

  it("goes landscape only with many stages, and links in the chosen language", () => {
    expect(marathonNeedsLandscape(4)).toBe(false);
    expect(marathonNeedsLandscape(5)).toBe(true);
    // Full width while they fit; narrower for a long series.
    expect(stageColumnWidth(3)).toBe(58);
    expect(stageColumnWidth(7)).toBe(58);
    expect(stageColumnWidth(12)).toBe(37);
    expect(marathonPrintPath(4, "en")).toBe("/print/marathons/4?lang=en");
  });

  it("renders a PDF with Lithuanian letters, in both languages", async () => {
    for (const p of [lt, en]) {
      const bytes = await renderToBuffer(
        <MarathonPdf settings={settings} standings={standings} p={p} />,
      );
      expect(bytes.subarray(0, 4).toString()).toBe("%PDF");
      if (process.env.MARATHON_PDF_OUT) {
        writeFileSync(`${process.env.MARATHON_PDF_OUT}-${p.locale}.pdf`, bytes);
      }
    }
  });
});
