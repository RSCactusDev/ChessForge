import type { PrintT } from "@/components/print/usePrintT";
import type { PairingsSheet_Serialize as Sheet } from "@/lib/bindings";
import { formatPoints } from "@/lib/score";
import { NOTATION } from "../results";
import { num, PlayerName, td, th } from "./cells";
import { showsResult } from "./lib";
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
      <table className="w-full">
        <thead>
          <tr>
            <th className={`${th} ${num}`}>{t("print.columns.board")}</th>
            <th className={`${th} ${num}`}>{t("print.columns.startNumber")}</th>
            <th className={th}>{t("print.columns.white")}</th>
            <th className={`${th} ${num}`}>{t("print.columns.rating")}</th>
            <th className={`${th} ${num}`}>{t("print.columns.points")}</th>
            <th className={`${th} text-center`}>{t("print.columns.result")}</th>
            <th className={`${th} ${num}`}>{t("print.columns.points")}</th>
            <th className={`${th} ${num}`}>{t("print.columns.startNumber")}</th>
            <th className={th}>{t("print.columns.black")}</th>
            <th className={`${th} ${num}`}>{t("print.columns.rating")}</th>
          </tr>
        </thead>
        <tbody>
          {sheet.boards.map((b) => (
            <tr key={b.board}>
              <td className={`${td} ${num}`}>{b.board}</td>
              <td className={`${td} ${num}`}>{b.white.startNumber}</td>
              <td className={td}>
                <PlayerName player={b.white} />
              </td>
              <td className={`${td} ${num}`}>{b.white.rating ?? ""}</td>
              <td className={`${td} ${num}`}>{score(b.whitePoints)}</td>
              <td className={`${td} min-w-20 text-center font-semibold`}>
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
