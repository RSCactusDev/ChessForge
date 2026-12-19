import { Document, Page, Text, View } from "@react-pdf/renderer";
import { PdfPageNumbers } from "@/components/print/pdf/PdfPageNumbers";
import { s as base, pdfStyles } from "@/components/print/pdf/styles";
import type { PrintT } from "@/components/print/usePrintT";
import type { MarathonSettings, MarathonStandings } from "@/lib/bindings";
import { displayName } from "@/lib/names";
import { formatPlace, formatPoints } from "@/lib/score";
import { stagePlace, stageScore } from "../lib";
import { marathonNeedsLandscape, stageColumnWidth, stageStatus } from "./lib";

type Col = { width?: number; flex?: number; align?: "right" | "center" };
const cell = (col: Col) => [
  col.flex ? { flex: col.flex } : { width: col.width },
  col.align === "right" ? base.right : col.align === "center" ? base.center : {},
];

type Props = { settings: MarathonSettings; standings: MarathonStandings; p: PrintT };

export function MarathonPdf({ settings, standings, p }: Props) {
  const { t } = p;
  const s = pdfStyles(p.template);
  const stageWidth = stageColumnWidth(standings.stages.length);
  const stageLabel = (i: number) => t("marathons.standings.stageShort", { number: i + 1 });
  const cols: [string, Col][] = [
    [t("print.columns.place"), { width: 30, align: "right" }],
    [t("print.columns.name"), { flex: 1 }],
    ...standings.stages.map(
      (_, i) => [stageLabel(i), { width: stageWidth, align: "center" }] as [string, Col],
    ),
    [t("marathons.standings.total"), { width: 42, align: "right" }],
    [t("marathons.standings.best"), { width: 60, align: "right" }],
    [t("marathons.standings.placeSum"), { width: 50, align: "right" }],
  ];
  const totalColumn = 2 + standings.stages.length;
  const title = t("marathons.print.title");
  return (
    <Document title={`${settings.name} – ${title}`} language={p.locale}>
      <Page
        size="A4"
        orientation={marathonNeedsLandscape(standings.stages.length) ? "landscape" : "portrait"}
        style={s.page}
      >
        <View style={s.header}>
          <Text style={s.name}>{settings.name}</Text>
          <Text style={s.details}>{t(`marathons.scoring.${settings.scoring}`)}</Text>
          <Text style={s.title}>{title}</Text>
        </View>
        <View style={s.headRow} fixed>
          {cols.map(([label, col], i) => (
            // biome-ignore lint/suspicious/noArrayIndexKey: fixed columns
            <Text key={i} style={[s.th, ...cell(col)]}>
              {label}
            </Text>
          ))}
        </View>
        {standings.rows.map((row) => {
          const values = [
            formatPlace(row.place, row.placeTo),
            displayName(row),
            ...row.stages.map((r) => (r ? `${stageScore(r)} (${stagePlace(r)})` : "–")),
            formatPoints(row.total),
            formatPoints(row.best),
            String(row.placeSum),
          ];
          return (
            <View key={row.player} style={s.row} wrap={false}>
              {cols.map(([, col], i) => (
                // biome-ignore lint/suspicious/noArrayIndexKey: fixed columns
                <Text key={i} style={[s.td, ...cell(col), i === totalColumn ? s.bold : {}]}>
                  {values[i]}
                </Text>
              ))}
            </View>
          );
        })}
        <View style={s.note} wrap={false}>
          <Text style={s.bold}>{t("marathons.print.stages")}</Text>
          {standings.stages.map((stage, i) => (
            <Text key={stage.tournament}>
              {`${stageLabel(i)} – ${stage.name} (${stageStatus(stage, p)})`}
            </Text>
          ))}
          <Text style={{ marginTop: 4 }}>{t("marathons.print.legend")}</Text>
          <Text>{t("marathons.page.tiebreakNote")}</Text>
        </View>
        <PdfPageNumbers />
      </Page>
    </Document>
  );
}
