import { Document, Page, Text, View } from "@react-pdf/renderer";
import { PdfPageNumbers } from "@/components/print/pdf/PdfPageNumbers";
import { pdfStyles } from "@/components/print/pdf/styles";
import type { PrintT } from "@/components/print/usePrintT";
import type { LocalRating_Serialize as LocalRating, TimeControl } from "@/lib/bindings";
import { formatDay } from "@/lib/formatDay";
import { displayName } from "@/lib/names";
import { formatChange } from "@/lib/ratingFormat";
import { formatPoints } from "@/lib/score";
import { lastChange } from "../lib";

type Props = {
  lines: LocalRating[];
  timeControl: TimeControl;
  history: boolean;
  date: string;
  clubStart: number;
  p: PrintT;
};

const W = { rank: 28, rating: 48, games: 40, start: 48, change: 84 };

export function LocalRatingsPdf({ lines, timeControl, history, date, clubStart, p }: Props) {
  const { t, locale } = p;
  const s = pdfStyles(p.template);
  const title = t("localRatings.print.title", {
    timeControl: t(`tournaments.timeControl.${timeControl}`),
  });
  const right = (width: number) => [s.td, s.right, { width }];
  return (
    <Document title={title} language={locale}>
      <Page size="A4" style={s.page}>
        <View style={s.header}>
          <Text style={s.details}>
            {t("localRatings.print.asOf", { date: formatDay(date, locale) })}
          </Text>
          <Text style={s.title}>{title}</Text>
        </View>
        <View style={s.headRow} fixed>
          <Text style={[s.th, s.right, { width: W.rank }]}>{t("localRatings.columns.rank")}</Text>
          <Text style={[s.th, { flex: 1 }]}>{t("localRatings.columns.name")}</Text>
          <Text style={[s.th, s.right, { width: W.rating }]}>
            {t("localRatings.columns.rating")}
          </Text>
          <Text style={[s.th, s.right, { width: W.games }]}>{t("localRatings.columns.games")}</Text>
          <Text style={[s.th, s.right, { width: W.start }]}>{t("localRatings.columns.start")}</Text>
          <Text style={[s.th, s.right, { width: W.change }]}>
            {t("localRatings.columns.lastChange")}
          </Text>
        </View>
        {lines.map((line, i) => {
          const change = lastChange(line);
          return (
            <View key={line.player} wrap={false}>
              <View style={s.row}>
                <Text style={right(W.rank)}>{String(i + 1)}</Text>
                <Text style={[s.td, s.bold, { flex: 1 }]}>{displayName(line)}</Text>
                <Text style={[...right(W.rating), s.bold]}>{String(line.rating)}</Text>
                <Text style={right(W.games)}>{String(line.games)}</Text>
                <Text
                  style={right(W.start)}
                >{`${line.start}${line.startFromFide ? "" : "*"}`}</Text>
                <Text style={right(W.change)}>
                  {change === null ? "—" : formatChange(change, locale)}
                </Text>
              </View>
              {history &&
                line.history.map((e) => (
                  <View key={e.tournament} style={{ flexDirection: "row", fontSize: 8 }}>
                    <Text style={{ width: W.rank }} />
                    <Text style={[s.td, { flex: 1, paddingLeft: 12 }]}>
                      {`${formatDay(e.endDate, locale)} · ${e.name}`}
                    </Text>
                    <Text style={right(W.games)}>{String(e.report.games.length)}</Text>
                    <Text style={right(W.start + W.rating)}>
                      {`${formatPoints(e.report.score)} · ${e.report.before}–${e.report.after}`}
                    </Text>
                    <Text style={right(W.change)}>{formatChange(e.report.change, locale)}</Text>
                  </View>
                ))}
            </View>
          );
        })}
        <Text style={s.note}>{t("localRatings.print.clubStartNote", { rating: clubStart })}</Text>
        <PdfPageNumbers />
      </Page>
    </Document>
  );
}
