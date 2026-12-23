import { MiniBoard, pieceLetters } from "@/components/MiniBoard";
import type { PrintT } from "@/components/print/usePrintT";
import type { PairingsSheet_Serialize as Sheet } from "@/lib/bindings";
import { formatPoints } from "@/lib/score";
import { NOTATION } from "../results";
import { num, PlayerName, td, th } from "./cells";
import { showsResult, startPositionText } from "./lib";
import { PrintHeader } from "./PrintHeader";

type Props = { sheet: Sheet; withResults: boolean; p: PrintT };

const score = (points: number | null) => (points === null ? "" : formatPoints(points));

/** Round pairings: to post before the round (results blank) or after it. */
export function PairingsSheet({ sheet, withResults, p }: Props) {
  const { t } = p;
  return (
    <>
      <PrintHeader
        header={sheet.header}
        title={t("print.roundOf", { number: sheet.round, count: sheet.roundCount })}
        p={p}
      />
      {sheet.startPosition && (
        <div className="mb-4 flex break-inside-avoid items-center gap-4">
          <MiniBoard position={sheet.startPosition} className="size-[42mm]" />
          <div>
            <p className="font-semibold text-[13pt]">
              {t("chess960.position", { number: sheet.startPosition.number })}
            </p>
            <p className="text-[13pt] tracking-widest">
              {pieceLetters(sheet.startPosition.backRank, t)}
            </p>
          </div>
        </div>
      )}
      <PairingsTable sheet={sheet} withResults={withResults} p={p} />
    </>
  );
}

/** Every round's pairings with results, one after another (a report part). */
export function AllPairingsSheet({ sheets, p }: { sheets: readonly Sheet[]; p: PrintT }) {
  const first = sheets[0];
  if (!first) return null;
  return (
    <>
      <PrintHeader header={first.header} title={p.t("print.kinds.allPairings")} p={p} />
      {sheets.map((sheet) => (
        <div key={sheet.round} className="mb-6 break-inside-avoid">
          <h2 className="mb-1 font-semibold text-[11pt]">
            {p.t("print.roundOf", { number: sheet.round, count: sheet.roundCount })}
            {sheet.startPosition && ` · ${startPositionText(sheet.startPosition, p.t)}`}
          </h2>
          <PairingsTable sheet={sheet} withResults p={p} />
        </div>
      ))}
    </>
  );
}

/** Board, No., White, Rtg, Pts, Result, Pts, No., Black, Rtg. */
/** A heading cell centred (`th` itself is left-aligned). */
const thCenter = th.replace("text-left", "text-center");

const COLUMN_WIDTHS = ["6%", "5%", "25%", "6%", "6%", "11%", "6%", "5%", "24%", "6%"];

/** A round's boards, bye and absences. */
function PairingsTable({ sheet, withResults, p }: Props) {
  const { t } = p;
  return (
    <>
      {/* Fixed column widths, so every round's table lines up with the others. */}
      <table className="w-full table-fixed">
        <colgroup>
          {COLUMN_WIDTHS.map((width, i) => (
            // biome-ignore lint/suspicious/noArrayIndexKey: fixed columns
            <col key={i} style={{ width }} />
          ))}
        </colgroup>
        <thead>
          <tr>
            <th className={`${th} ${num}`}>{t("print.columns.board")}</th>
            <th className={`${th} ${num}`}>{t("print.columns.startNumber")}</th>
            <th className={th}>{t("print.columns.white")}</th>
            <th className={`${th} ${num}`}>{t("print.columns.rating")}</th>
            <th className={`${th} ${num}`}>{t("print.columns.points")}</th>
            <th className={thCenter}>{t("print.columns.result")}</th>
            <th className={`${th} ${num}`}>{t("print.columns.points")}</th>
            <th className={`${th} ${num}`}>{t("print.columns.startNumber")}</th>
            <th className={th}>{t("print.columns.black")}</th>
            <th className={`${th} ${num}`}>{t("print.columns.rating")}</th>
          </tr>
        </thead>
        <tbody>
          {sheet.boards.map((b) => (
            <tr key={b.board}>
              <td className={`${td} ${num} whitespace-nowrap`}>
                {b.checkers && `${t("standings.checkersMark")} `}
                {b.board}
              </td>
              <td className={`${td} ${num}`}>{b.white.startNumber}</td>
              <td className={td}>
                <PlayerName player={b.white} />
              </td>
              <td className={`${td} ${num}`}>{b.white.rating ?? ""}</td>
              <td className={`${td} ${num}`}>{score(b.whitePoints)}</td>
              <td className={`${td} text-center font-semibold`}>
                {b.notPlayed
                  ? t("print.notPlayed")
                  : b.result !== null && showsResult(b, withResults)
                    ? NOTATION[b.result]
                    : ""}
              </td>
              <td className={`${td} ${num}`}>{score(b.blackPoints)}</td>
              <td className={`${td} ${num}`}>{b.black.startNumber}</td>
              <td className={td}>
                <PlayerName player={b.black} />
              </td>
              <td className={`${td} ${num}`}>{b.black.rating ?? ""}</td>
            </tr>
          ))}
        </tbody>
      </table>
      {sheet.boards.some((b) => b.checkers) && (
        <p className="mt-1 text-[8.5pt]">{t("print.checkersBoards")}</p>
      )}
      {sheet.bye && (
        <p className="mt-3">
          <span className="font-semibold">{t("print.bye")}:</span> {sheet.bye.player.startNumber}.{" "}
          <PlayerName player={sheet.bye.player} />
          {sheet.bye.pointsBefore !== null && ` (${formatPoints(sheet.bye.pointsBefore)})`} +
          {formatPoints(sheet.bye.byePoints)}
        </p>
      )}
      {sheet.absences.map((a) => (
        <p key={a.player.id} className={sheet.bye ? undefined : "mt-3"}>
          <span className="font-semibold">{t(`print.${a.kind}`)}:</span> {a.player.startNumber}.{" "}
          <PlayerName player={a.player} />
          {a.pointsBefore !== null && ` (${formatPoints(a.pointsBefore)})`}
          {a.kind === "halfPointBye" && " +½"}
        </p>
      ))}
    </>
  );
}
