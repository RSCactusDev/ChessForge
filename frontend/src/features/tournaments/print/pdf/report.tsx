import { Document, Page, Text, View } from "@react-pdf/renderer";
import type { ReactNode } from "react";
import { pdfStyles } from "@/components/print/pdf/styles";
import type { PrintT } from "@/components/print/usePrintT";
import type {
  ColorCell,
  ColorsSheet_Serialize as ColorsSheet,
  PlayerListSheet_Serialize as PlayerListSheet,
} from "@/lib/bindings";
import { colorSymbol } from "../../standings";
import { colorsNeedLandscape } from "../lib";
import { withdrawalNote } from "../PlayerListSheet";
import { PdfHeader, PdfPageNumbers, playerName } from "./PdfParts";

const n = (value: number | null | undefined) =>
  value === null || value === undefined ? "" : String(value);

/** The player list as a PDF page. */
export function PlayerListPage({ sheet, p }: { sheet: PlayerListSheet; p: PrintT }) {
  const { t } = p;
  const s = pdfStyles(p.template);
  const fide = sheet.header.timeControl !== "checkers";
  return (
    <Page size="A4" style={s.page}>
      <PdfHeader header={sheet.header} title={t("print.kinds.playerList")} p={p} />
      <View style={s.headRow} fixed>
        <Text style={[s.th, s.right, { width: 26 }]}>{t("print.columns.startNumber")}</Text>
        <Text style={[s.th, { flex: 1 }]}>{t("print.columns.name")}</Text>
        {fide && <Text style={[s.th, s.right, { width: 62 }]}>{t("print.columns.fideId")}</Text>}
        <Text style={[s.th, s.right, { width: 34 }]}>
          {sheet.header.mixedGames ? t("tournaments.ratingChess") : t("print.columns.rating")}
        </Text>
        {sheet.header.mixedGames && (
          <Text style={[s.th, s.right, { width: 34 }]}>{t("tournaments.ratingCheckers")}</Text>
        )}
        <Text style={[s.th, { width: 70 }]}>{t("print.columns.city")}</Text>
        <Text style={[s.th, { width: 110 }]}>{t("print.columns.club")}</Text>
        <Text style={[s.th, s.right, { width: 44 }]}>{t("print.columns.birthYear")}</Text>
      </View>
      {sheet.lines.map((l) => {
        const note = withdrawalNote(l, p);
        return (
          <View key={l.player.id} style={s.row} wrap={false}>
            <Text style={[s.td, s.right, { width: 26 }]}>{n(l.player.startNumber)}</Text>
            <Text style={[s.td, { flex: 1 }]}>
              {playerName(l.player) + (note ? `  (${note})` : "")}
            </Text>
            {fide && <Text style={[s.td, s.right, { width: 62 }]}>{n(l.fideId)}</Text>}
            <Text style={[s.td, s.right, { width: 34 }]}>{n(l.player.rating)}</Text>
            {sheet.header.mixedGames && (
              <Text style={[s.td, s.right, { width: 34 }]}>{n(l.player.checkersRating)}</Text>
            )}
            <Text style={[s.td, { width: 70 }]}>{l.player.city ?? ""}</Text>
            <Text style={[s.td, { width: 110 }]}>{l.player.club ?? ""}</Text>
            <Text style={[s.td, s.right, { width: 44 }]}>{n(l.birthYear)}</Text>
          </View>
        );
      })}
      <Text style={s.note}>{t("print.playerCount", { count: sheet.lines.length })}</Text>
      <PdfPageNumbers />
    </Page>
  );
}

/** A drawn White or Black mark (the PDF font has no ○ ●). */
function Disc({ filled }: { filled: boolean }) {
  return (
    <View
      style={{
        width: 6.5,
        height: 6.5,
        borderRadius: 3.25,
        borderWidth: 0.8,
        borderColor: "#000",
        backgroundColor: filled ? "#000" : "#fff",
      }}
    />
  );
}

function ColorMark({ color }: { color: ColorCell["color"] }): ReactNode {
  if (color === "white" || color === "black") return <Disc filled={color === "black"} />;
  return <Text>{colorSymbol(color)}</Text>;
}

/** The colors sheet as a PDF page. */
export function ColorsPage({ sheet, p }: { sheet: ColorsSheet; p: PrintT }) {
  const { t } = p;
  const s = pdfStyles(p.template);
  const landscape = colorsNeedLandscape(sheet.rounds);
  const width = 16;
  // As wide as the longest name (about 4.6 pt a letter at this size), not the page.
  const longest = Math.max(...sheet.lines.map((l) => playerName(l.player).length), 10);
  const nameWidth = Math.min(Math.round(longest * 4.6) + 12, 240);
  const rounds = Array.from({ length: sheet.rounds }, (_, i) => i + 1);
  const divider = (round: number) =>
    sheet.cycle > 0 && round === sheet.cycle + 1 ? { borderLeftWidth: 1.2 } : {};
  const box = (round: number) => ({
    width,
    alignItems: "center" as const,
    justifyContent: "center" as const,
    borderLeftWidth: 0.5,
    borderLeftColor: "#000",
    ...divider(round),
  });
  return (
    <Page size="A4" orientation={landscape ? "landscape" : "portrait"} style={s.page}>
      <PdfHeader header={sheet.header} title={t("print.kinds.colors")} p={p} />
      {sheet.rounds === 0 ? (
        <Text>{t("standings.colors.none")}</Text>
      ) : (
        <>
          <View style={s.headRow} fixed>
            <Text style={[s.th, s.right, { width: 26 }]}>{t("print.columns.startNumber")}</Text>
            <Text style={[s.th, { width: nameWidth }]}>{t("print.columns.name")}</Text>
            {rounds.map((r) => (
              <Text key={r} style={[s.th, s.center, box(r), { paddingHorizontal: 0 }]}>
                {r}
              </Text>
            ))}
            <Text style={[s.th, s.right, { width: 24 }]}>{t("standings.colors.whites")}</Text>
            <Text style={[s.th, s.right, { width: 24 }]}>{t("standings.colors.blacks")}</Text>
          </View>
          {sheet.lines.map((l) => (
            <View key={l.player.id} style={[s.row, { alignItems: "stretch" }]} wrap={false}>
              <Text style={[s.td, s.right, { width: 26 }]}>{n(l.player.startNumber)}</Text>
              <Text style={[s.td, { width: nameWidth }]}>{playerName(l.player)}</Text>
              {l.cells.map((c) => (
                <View
                  key={c.round}
                  style={[
                    box(c.round),
                    c.inLongRun ? { backgroundColor: "#c8c8c8" } : {},
                    c.forfeit ? { opacity: 0.4 } : {},
                  ]}
                >
                  <ColorMark color={c.color} />
                  {c.checkers && (
                    <Text style={{ position: "absolute", top: 0, right: 1, fontSize: 5.5 }}>
                      {t("standings.checkersMark")}
                    </Text>
                  )}
                </View>
              ))}
              <Text style={[s.td, s.right, { width: 24 }]}>{l.whites}</Text>
              <Text style={[s.td, s.right, { width: 24 }]}>{l.blacks}</Text>
            </View>
          ))}
          <View style={[s.note, { flexDirection: "row", alignItems: "center", gap: 3 }]}>
            <Disc filled={false} />
            <Text>{`${t("print.colorsKey.white")},`}</Text>
            <Disc filled />
            <Text>{t("print.colorsKey.black")}</Text>
          </View>
          <Text style={[s.note, { marginTop: 2 }]}>{t("print.colorsKey.rest")}</Text>
          {sheet.header.mixedGames && <Text style={s.note}>{t("standings.checkersLegend")}</Text>}
        </>
      )}
      <PdfPageNumbers />
    </Page>
  );
}

export function PlayerListPdf({ sheet, p }: { sheet: PlayerListSheet; p: PrintT }) {
  return (
    <Document title={`${sheet.header.name} – ${p.t("print.kinds.playerList")}`} language={p.locale}>
      <PlayerListPage sheet={sheet} p={p} />
    </Document>
  );
}

export function ColorsPdf({ sheet, p }: { sheet: ColorsSheet; p: PrintT }) {
  return (
    <Document title={`${sheet.header.name} – ${p.t("print.kinds.colors")}`} language={p.locale}>
      <ColorsPage sheet={sheet} p={p} />
    </Document>
  );
}

/** Several printouts in one PDF: each child is one part's page(s). */
export function ReportPdf({ name, p, children }: { name: string; p: PrintT; children: ReactNode }) {
  return (
    <Document title={`${name} – ${p.t("print.kinds.report")}`} language={p.locale}>
      {children}
    </Document>
  );
}
