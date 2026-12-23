import { Document, Page, Text, View } from "@react-pdf/renderer";
import { pieceLetters } from "@/components/MiniBoard";
import { PdfMedal } from "@/components/print/pdf/Decor";
import { PdfMiniBoard } from "@/components/print/pdf/PdfMiniBoard";
import { s as base, pdfStyles } from "@/components/print/pdf/styles";
import { medalRank } from "@/components/print/template";
import type { PrintT } from "@/components/print/usePrintT";
import type {
  CrosstableSheet_Serialize as CrosstableSheet,
  PairingsSheet_Serialize as PairingsSheet,
  ResultSlip_Serialize as ResultSlip,
  ResultSlips_Serialize as ResultSlips,
  StandingsSheet_Serialize as StandingsSheet,
} from "@/lib/bindings";
import type { LocalStanding, LocalStandings } from "@/lib/localStanding";
import { formatPlace, formatPoints } from "@/lib/score";
import { formatChange } from "../../ratings";
import { NOTATION } from "../../results";
import {
  crossSymbol,
  formatTiebreak,
  roundCellText,
  tiebreakKey,
  unpairedNote,
} from "../../standings";
import {
  chunk,
  isFinalSheet,
  SLIPS_PER_PAGE,
  sheetNeedsLandscape,
  showsResult,
  startNumberNote,
  startPositionText,
} from "../lib";
import { afterRoundTitle, standingsTitle } from "../StandingsSheet";
import { PdfHeader, PdfPageNumbers, playerName } from "./PdfParts";

const score = (points: number | null) => (points === null ? "" : formatPoints(points));
const n = (value: number | null | undefined) =>
  value === null || value === undefined ? "" : String(value);

/** The place cell: "3–4", with a medal before places 1–3 of final standings (charming). */
function PdfPlace({
  line,
  final,
  width,
  p,
}: {
  line: { place: number; placeTo: number };
  final: boolean;
  width: number;
  p: PrintT;
}) {
  const s = pdfStyles(p.template);
  const rank = medalRank(p.template, line.place, final);
  return (
    <View
      style={[
        s.td,
        { width, flexDirection: "row", justifyContent: "flex-end", alignItems: "center" },
      ]}
    >
      {rank && <PdfMedal rank={rank} />}
      <Text>{formatPlace(line.place, line.placeTo)}</Text>
    </View>
  );
}

/** The place column is wider in the charming template, for the medals. */
const placeWidth = (p: PrintT, width: number) => (p.template === "charming" ? width + 10 : width);

type Col = { width?: number; flex?: number; align?: "right" | "center" };
const cell = (col: Col) => [
  col.flex ? { flex: col.flex } : { width: col.width },
  col.align === "right" ? base.right : col.align === "center" ? base.center : {},
];

/** A round's boards, bye and absences (the body of a pairings page). */
function PairingsRows({
  sheet,
  withResults,
  fixedHead,
  p,
}: {
  sheet: PairingsSheet;
  withResults: boolean;
  /** Repeat the column heads on each page (a single round's own printout). */
  fixedHead: boolean;
  p: PrintT;
}) {
  const { t } = p;
  const s = pdfStyles(p.template);
  const cols: [string, Col][] = [
    [t("print.columns.board"), { width: 26, align: "right" }],
    [t("print.columns.startNumber"), { width: 24, align: "right" }],
    [t("print.columns.white"), { flex: 1 }],
    [t("print.columns.rating"), { width: 32, align: "right" }],
    [t("print.columns.points"), { width: 28, align: "right" }],
    [t("print.columns.result"), { width: 62, align: "center" }],
    [t("print.columns.points"), { width: 28, align: "right" }],
    [t("print.columns.startNumber"), { width: 24, align: "right" }],
    [t("print.columns.black"), { flex: 1 }],
    [t("print.columns.rating"), { width: 32, align: "right" }],
  ];
  return (
    <>
      <View style={s.headRow} fixed={fixedHead}>
        {cols.map(([label, col], i) => (
          // biome-ignore lint/suspicious/noArrayIndexKey: fixed columns
          <Text key={i} style={[s.th, ...cell(col)]}>
            {label}
          </Text>
        ))}
      </View>
      {sheet.boards.map((b) => {
        const result = b.notPlayed
          ? t("print.notPlayed")
          : b.result !== null && showsResult(b, withResults)
            ? NOTATION[b.result]
            : "";
        const values = [
          b.checkers ? `${t("standings.checkersMark")} ${b.board}` : String(b.board),
          n(b.white.startNumber),
          playerName(b.white),
          n(b.white.rating),
          score(b.whitePoints),
          result,
          score(b.blackPoints),
          n(b.black.startNumber),
          playerName(b.black),
          n(b.black.rating),
        ];
        return (
          <View key={b.board} style={s.row} wrap={false}>
            {cols.map(([, col], i) => (
              <Text
                // biome-ignore lint/suspicious/noArrayIndexKey: fixed columns
                key={i}
                style={[s.td, ...cell(col), i === 5 ? s.bold : {}]}
              >
                {values[i]}
              </Text>
            ))}
          </View>
        );
      })}
      {sheet.boards.some((b) => b.checkers) && (
        <Text style={s.note}>{t("print.checkersBoards")}</Text>
      )}
      {sheet.bye && (
        <Text style={{ marginTop: 8 }}>
          <Text style={s.bold}>{t("print.bye")}: </Text>
          {`${n(sheet.bye.player.startNumber)}. ${playerName(sheet.bye.player)}`}
          {sheet.bye.pointsBefore !== null ? ` (${formatPoints(sheet.bye.pointsBefore)})` : ""}
          {` +${formatPoints(sheet.bye.byePoints)}`}
        </Text>
      )}
      {sheet.absences.map((a) => (
        <Text key={a.player.id}>
          <Text style={s.bold}>{t(`print.${a.kind}`)}: </Text>
          {`${n(a.player.startNumber)}. ${playerName(a.player)}`}
          {a.pointsBefore !== null ? ` (${formatPoints(a.pointsBefore)})` : ""}
          {a.kind === "halfPointBye" ? " +½" : ""}
        </Text>
      ))}
    </>
  );
}

export function PairingsPdf({
  sheet,
  withResults,
  p,
}: {
  sheet: PairingsSheet;
  withResults: boolean;
  p: PrintT;
}) {
  const { t } = p;
  const s = pdfStyles(p.template);
  const title = t("print.roundOf", { number: sheet.round, count: sheet.roundCount });
  return (
    <Document title={`${sheet.header.name} – ${title}`} language={p.locale}>
      <Page size="A4" style={s.page}>
        <PdfHeader header={sheet.header} title={title} p={p} />
        {sheet.startPosition && (
          <View style={{ flexDirection: "row", alignItems: "center", gap: 12, marginBottom: 10 }}>
            <PdfMiniBoard position={sheet.startPosition} size={118} />
            <View>
              <Text style={[s.bold, { fontSize: 13 }]}>
                {t("chess960.position", { number: sheet.startPosition.number })}
              </Text>
              <Text style={{ fontSize: 13, letterSpacing: 1.5 }}>
                {pieceLetters(sheet.startPosition.backRank, t)}
              </Text>
            </View>
          </View>
        )}
        <PairingsRows sheet={sheet} withResults={withResults} fixedHead p={p} />
        <PdfPageNumbers />
      </Page>
    </Document>
  );
}

/** Board rows that fit on one A4 page under a round heading. */
const ROUND_ROWS_PER_PAGE = 30;

/** Every round's pairings with results, one after another (a report part). */
export function AllPairingsPage({ sheets, p }: { sheets: readonly PairingsSheet[]; p: PrintT }) {
  const { t } = p;
  const s = pdfStyles(p.template);
  const first = sheets[0];
  if (!first) return null;
  return (
    <Page size="A4" style={s.page}>
      <PdfHeader header={first.header} title={t("print.kinds.allPairings")} p={p} />
      {sheets.map((sheet) => (
        // A round stays on one page unless it is longer than a page.
        <View
          key={sheet.round}
          style={{ marginBottom: 12 }}
          wrap={sheet.boards.length + sheet.absences.length > ROUND_ROWS_PER_PAGE}
        >
          <Text style={[s.bold, { fontSize: 11, marginBottom: 3 }]} minPresenceAhead={60}>
            {t("print.roundOf", { number: sheet.round, count: sheet.roundCount })}
            {sheet.startPosition ? ` · ${startPositionText(sheet.startPosition, t)}` : ""}
          </Text>
          <PairingsRows sheet={sheet} withResults fixedHead={false} p={p} />
        </View>
      ))}
      <PdfPageNumbers />
    </Page>
  );
}

export function SlipsPdf({ sheet, p }: { sheet: ResultSlips; p: PrintT }) {
  const { t } = p;
  const s = pdfStyles(p.template);
  const pages = chunk(sheet.slips, SLIPS_PER_PAGE);
  const title = `${t("print.slip.title")} · ${t("print.round", { number: sheet.round })}`;
  return (
    <Document title={`${sheet.header.name} – ${title}`} language={p.locale}>
      {pages.length === 0 ? (
        <Page size="A4" style={s.page}>
          <Text>{t("print.noSlips")}</Text>
        </Page>
      ) : (
        pages.map((slips) => (
          <Page
            key={slips[0]?.board}
            size="A4"
            style={[s.page, { padding: 20, flexDirection: "row", flexWrap: "wrap" }]}
          >
            {slips.map((slip) => (
              <Slip key={slip.board} slip={slip} sheet={sheet} p={p} />
            ))}
          </Page>
        ))
      )}
    </Document>
  );
}

function Slip({ slip, sheet, p: { t } }: { slip: ResultSlip; sheet: ResultSlips; p: PrintT }) {
  return (
    <View
      style={{
        width: "50%",
        height: "50%",
        padding: 16,
        borderWidth: 0.75,
        borderStyle: "dashed",
        borderColor: "#777",
      }}
    >
      <Text style={{ fontSize: 8 }}>{sheet.header.name}</Text>
      <Text style={{ fontSize: 12, fontWeight: 700, marginTop: 2 }}>
        {`${t("print.slip.title")} · ${t("print.round", { number: sheet.round })} · ${t("print.slip.board", { board: slip.board })}`}
        {sheet.header.mixedGames
          ? ` · ${t(`tournaments.game.${slip.checkers ? "checkers" : "chess"}`)}`
          : ""}
      </Text>
      {sheet.startPosition && (
        <Text style={{ fontSize: 9, marginTop: 2 }}>
          {startPositionText(sheet.startPosition, t)}
        </Text>
      )}
      <Text style={{ fontSize: 8, marginTop: 14 }}>{t("print.slip.white")}</Text>
      <Text
        style={[base.bold, { fontSize: 11 }]}
      >{`${n(slip.white.startNumber)}. ${playerName(slip.white)}`}</Text>
      <Text style={{ fontSize: 8, marginTop: 8 }}>{t("print.slip.black")}</Text>
      <Text
        style={[base.bold, { fontSize: 11 }]}
      >{`${n(slip.black.startNumber)}. ${playerName(slip.black)}`}</Text>
      <Text style={{ fontSize: 8, marginTop: 14 }}>{t("print.slip.result")}</Text>
      <View style={{ flexDirection: "row", justifyContent: "space-around", marginTop: 4 }}>
        {["1-0", "½-½", "0-1"].map((r) => (
          <Text key={r} style={{ fontSize: 16, fontWeight: 700 }}>
            {r}
          </Text>
        ))}
      </View>
      <View style={{ flexDirection: "row", marginTop: "auto", gap: 20 }}>
        {[t("print.slip.whiteSignature"), t("print.slip.blackSignature")].map((label) => (
          <Text key={label} style={{ flex: 1, borderTopWidth: 0.75, paddingTop: 2, fontSize: 8 }}>
            {label}
          </Text>
        ))}
      </View>
    </View>
  );
}

function localValues(local: LocalStanding | undefined, locale: string): string[] {
  return local ? [String(local.after), formatChange(local.change, locale)] : ["—", "—"];
}

export function StandingsPage({
  sheet,
  withRatingChange,
  localRatings,
  p,
}: {
  sheet: StandingsSheet;
  withRatingChange: boolean;
  localRatings?: LocalStandings;
  p: PrintT;
}) {
  const { t, locale } = p;
  const s = pdfStyles(p.template);
  const cols: [string, Col][] = [
    [t("print.columns.place"), { width: placeWidth(p, 30), align: "right" }],
    ...(sheet.category
      ? [[t("standings.category.overall"), { width: 48, align: "right" }] as [string, Col]]
      : []),
    [t("print.columns.startNumber"), { width: 24, align: "right" }],
    [t("print.columns.name"), { flex: 1 }],
    [
      sheet.header.mixedGames ? t("tournaments.ratingChess") : t("print.columns.rating"),
      { width: 32, align: "right" },
    ],
    ...(sheet.header.mixedGames
      ? [[t("tournaments.ratingCheckers"), { width: 32, align: "right" }] as [string, Col]]
      : []),
    [t("print.columns.points"), { width: 30, align: "right" }],
    ...sheet.tiebreaks.map(
      (tb) => [t(`standings.tiebreakShort.${tb}`), { width: 38, align: "right" }] as [string, Col],
    ),
    ...(withRatingChange
      ? [[t("print.columns.ratingChange"), { width: 36, align: "right" }] as [string, Col]]
      : []),
    ...(localRatings
      ? ([
          [t("localRatings.ratingColumn"), { width: 40, align: "right" }],
          [t("localRatings.changeColumn"), { width: 52, align: "right" }],
        ] as [string, Col][])
      : []),
  ];
  // Before the points: place, start number, name, rating, and the optional columns.
  const pointsColumn = 4 + (sheet.category ? 1 : 0) + (sheet.header.mixedGames ? 1 : 0);
  const title = standingsTitle(sheet, p);
  return (
    <Page size="A4" style={s.page}>
      <PdfHeader header={sheet.header} title={title} p={p} />
      <View style={s.headRow} fixed>
        {cols.map(([label, col], i) => (
          // biome-ignore lint/suspicious/noArrayIndexKey: fixed columns
          <Text key={i} style={[s.th, ...cell(col)]}>
            {label}
          </Text>
        ))}
      </View>
      {sheet.lines.map((l) => {
        const values = [
          formatPlace(l.place, l.placeTo),
          ...(sheet.category
            ? [l.overall ? formatPlace(l.overall.place, l.overall.placeTo) : ""]
            : []),
          n(l.player.startNumber),
          playerName(l.player) + (l.withdrawn ? ` (${t("print.withdrawn")})` : ""),
          n(l.player.rating),
          ...(sheet.header.mixedGames ? [n(l.player.checkersRating)] : []),
          formatPoints(l.points),
          ...l.tiebreaks.map(formatTiebreak),
          ...(withRatingChange
            ? [l.ratingChange === null ? "—" : formatChange(l.ratingChange, locale)]
            : []),
          ...(localRatings ? localValues(localRatings.get(l.player.id), locale) : []),
        ];
        return (
          <View key={l.player.id} style={s.row} wrap={false}>
            {cols.map(([, col], i) =>
              i === 0 ? (
                <PdfPlace
                  key="place"
                  line={l}
                  final={isFinalSheet(sheet)}
                  width={col.width ?? 30}
                  p={p}
                />
              ) : (
                // biome-ignore lint/suspicious/noArrayIndexKey: fixed columns
                <Text key={i} style={[s.td, ...cell(col), i === pointsColumn ? s.bold : {}]}>
                  {values[i]}
                </Text>
              ),
            )}
          </View>
        );
      })}
      {sheet.category && sheet.lines.length === 0 && (
        <Text style={s.note}>{t("standings.category.none")}</Text>
      )}
      {sheet.category && <Text style={s.note}>{t("standings.category.note")}</Text>}
      {sheet.tiebreaks.length > 0 && <Text style={s.note}>{tiebreakKey(t, sheet.tiebreaks)}</Text>}
      <Annulled players={sheet.annulled} p={p} />
      {localRatings && <Text style={s.note}>{t("localRatings.standingsHint")}</Text>}
      <PdfPageNumbers />
    </Page>
  );
}

export function StandingsPdf(props: Parameters<typeof StandingsPage>[0]) {
  const { sheet, p } = props;
  const title = standingsTitle(sheet, p);
  return (
    <Document title={`${sheet.header.name} – ${title}`} language={p.locale}>
      <StandingsPage {...props} />
    </Document>
  );
}

function Annulled({ players, p: { t } }: { players: StandingsSheet["annulled"]; p: PrintT }) {
  if (players.length === 0) return null;
  return (
    <View style={{ marginTop: 10 }} wrap={false}>
      <Text style={base.bold}>{t("print.annulled")}</Text>
      {players.map((player) => (
        <Text key={player.id}>{`${n(player.startNumber)}. ${playerName(player)}`}</Text>
      ))}
    </View>
  );
}

type CrosstablePdfProps = {
  sheet: CrosstableSheet;
  /** Row (and grid column) numbers; default 1, 2, 3… in ranking order. */
  labels?: readonly number[];
  p: PrintT;
};

export function CrosstablePage({ sheet, labels, p }: CrosstablePdfProps) {
  if (sheet.swiss) return <SwissCrosstablePage sheet={sheet} labels={labels} p={p} />;
  const { t } = p;
  const s = pdfStyles(p.template);
  const landscape = sheetNeedsLandscape(sheet);
  const slot = 17;
  const box = { borderWidth: 0.5, borderColor: "#999", width: slot, textAlign: "center" as const };
  const title = afterRoundTitle("crosstable", sheet.afterRound, sheet.roundCount, p);
  return (
    <Page
      size="A4"
      orientation={landscape ? "landscape" : "portrait"}
      style={[s.page, { fontSize: 8.5 }]}
    >
      <PdfHeader header={sheet.header} title={title} p={p} />
      <View style={s.headRow} fixed>
        <Text style={[s.th, s.right, { width: placeWidth(p, 28) }]}>
          {t("print.columns.place")}
        </Text>
        <Text style={[s.th, { flex: 1 }]}>{t("print.columns.name")}</Text>
        <Text style={[s.th, s.right, { width: 30 }]}>{t("print.columns.rating")}</Text>
        {sheet.lines.map((l, i) => (
          <Text
            key={l.player.id}
            style={[s.th, s.center, { width: slot * sheet.gamesPerPair, paddingHorizontal: 0 }]}
          >
            {labels?.[i] ?? i + 1}
          </Text>
        ))}
        <Text style={[s.th, s.right, { width: 28 }]}>{t("print.columns.points")}</Text>
        {sheet.tiebreaks.map((tb) => (
          <Text key={tb} style={[s.th, s.right, { width: 32 }]}>
            {t(`standings.tiebreakShort.${tb}`)}
          </Text>
        ))}
      </View>
      {sheet.lines.map((l, row) => (
        <View key={l.player.id} style={[s.row, { alignItems: "stretch" }]} wrap={false}>
          <PdfPlace line={l} final={isFinalSheet(sheet)} width={placeWidth(p, 28)} p={p} />
          <Text style={[s.td, { flex: 1 }]}>
            {`${labels?.[row] ?? row + 1}. ${playerName(l.player)}${startNumberNote(l.player.startNumber, labels)}`}
            {l.byes.length > 0 || l.absences.length > 0
              ? `  (${unpairedNote(t, "print", l.byes, l.absences)})`
              : ""}
          </Text>
          <Text style={[s.td, s.right, { width: 30 }]}>{n(l.player.rating)}</Text>
          {l.cells.map((slots, column) =>
            slots.map((game, k) => (
              <Text
                // biome-ignore lint/suspicious/noArrayIndexKey: fixed slots per cycle
                key={`${column}-${k}`}
                style={[
                  box,
                  { paddingVertical: 2.5 },
                  column === row
                    ? { backgroundColor: "#888" }
                    : game?.color === "black"
                      ? { backgroundColor: "#ddd" }
                      : {},
                ]}
              >
                {column === row || !game ? "" : crossSymbol(game, t("standings.checkersMark"))}
              </Text>
            )),
          )}
          <Text style={[s.td, s.right, s.bold, { width: 28 }]}>{formatPoints(l.points)}</Text>
          {l.tiebreaks.map((v, i) => (
            <Text key={sheet.tiebreaks[i]} style={[s.td, s.right, { width: 32 }]}>
              {formatTiebreak(v)}
            </Text>
          ))}
        </View>
      ))}
      <Text style={s.note}>{t("print.legend")}</Text>
      {sheet.header.mixedGames && <Text style={s.note}>{t("standings.checkersLegend")}</Text>}
      {sheet.tiebreaks.length > 0 && <Text style={s.note}>{tiebreakKey(t, sheet.tiebreaks)}</Text>}
      <Annulled players={sheet.annulled} p={p} />
      <PdfPageNumbers />
    </Page>
  );
}

export function CrosstablePdf(props: CrosstablePdfProps) {
  const { sheet, p } = props;
  const title = afterRoundTitle("crosstable", sheet.afterRound, sheet.roundCount, p);
  return (
    <Document title={`${sheet.header.name} – ${title}`} language={p.locale}>
      <CrosstablePage {...props} />
    </Document>
  );
}

/** The Swiss crosstable as a PDF: ranking order, one column per round ("12w1"). */
function SwissCrosstablePage({ sheet, labels, p }: CrosstablePdfProps) {
  const { t } = p;
  const s = pdfStyles(p.template);
  const landscape = sheetNeedsLandscape(sheet);
  const rounds = sheet.lines[0]?.rounds.map((c) => c.round) ?? [];
  const width = 34;
  const box = { borderWidth: 0.5, borderColor: "#999", width, textAlign: "center" as const };
  const title = afterRoundTitle("crosstable", sheet.afterRound, sheet.roundCount, p);
  return (
    <Page
      size="A4"
      orientation={landscape ? "landscape" : "portrait"}
      style={[s.page, { fontSize: 8 }]}
    >
      <PdfHeader header={sheet.header} title={title} p={p} />
      <View style={s.headRow} fixed>
        <Text style={[s.th, s.right, { width: placeWidth(p, 28) }]}>
          {t("print.columns.place")}
        </Text>
        <Text style={[s.th, { flex: 1 }]}>{t("print.columns.name")}</Text>
        <Text style={[s.th, s.right, { width: 30 }]}>{t("print.columns.rating")}</Text>
        {rounds.map((round) => (
          <Text key={round} style={[s.th, s.center, { width, paddingHorizontal: 0 }]}>
            {t("standings.swiss.round", { number: round })}
          </Text>
        ))}
        <Text style={[s.th, s.right, { width: 28 }]}>{t("print.columns.points")}</Text>
        {sheet.tiebreaks.map((tb) => (
          <Text key={tb} style={[s.th, s.right, { width: 32 }]}>
            {t(`standings.tiebreakShort.${tb}`)}
          </Text>
        ))}
      </View>
      {sheet.lines.map((l, row) => (
        <View key={l.player.id} style={[s.row, { alignItems: "stretch" }]} wrap={false}>
          <PdfPlace line={l} final={isFinalSheet(sheet)} width={placeWidth(p, 28)} p={p} />
          <Text
            style={[s.td, { flex: 1 }]}
          >{`${labels?.[row] ?? row + 1}. ${playerName(l.player)}${startNumberNote(l.player.startNumber, labels)}`}</Text>
          <Text style={[s.td, s.right, { width: 30 }]}>{n(l.player.rating)}</Text>
          {l.rounds.map((c) => (
            <Text
              key={c.round}
              style={[
                box,
                { paddingVertical: 2.5 },
                c.color === "black" ? { backgroundColor: "#ddd" } : {},
              ]}
            >
              {roundCellText(t, c)}
            </Text>
          ))}
          <Text style={[s.td, s.right, s.bold, { width: 28 }]}>{formatPoints(l.points)}</Text>
          {l.tiebreaks.map((v, i) => (
            <Text key={sheet.tiebreaks[i]} style={[s.td, s.right, { width: 32 }]}>
              {formatTiebreak(v)}
            </Text>
          ))}
        </View>
      ))}
      <Text style={s.note}>{t("standings.swiss.legend")}</Text>
      {sheet.header.mixedGames && <Text style={s.note}>{t("standings.checkersLegend")}</Text>}
      {sheet.tiebreaks.length > 0 && <Text style={s.note}>{tiebreakKey(t, sheet.tiebreaks)}</Text>}
      <Annulled players={sheet.annulled} p={p} />
      <PdfPageNumbers />
    </Page>
  );
}
