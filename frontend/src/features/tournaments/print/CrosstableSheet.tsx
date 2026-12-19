import type { PrintT } from "@/components/print/usePrintT";
import type { CrosstableSheet_Serialize as Sheet } from "@/lib/bindings";
import { formatPoints } from "@/lib/score";
import {
  crossSymbol,
  formatTiebreak,
  roundCellText,
  tiebreakKey,
  unpairedNote,
} from "../standings";
import { isFinalSheet, num, Place, PlayerName, td, th } from "./cells";
import { startNumberNote } from "./lib";
import { PrintHeader } from "./PrintHeader";
import { AnnulledList, afterRoundTitle } from "./StandingsSheet";

type Props = {
  sheet: Sheet;
  /** Row (and grid column) numbers; default 1, 2, 3… in ranking order. */
  labels?: readonly number[];
  p: PrintT;
};

/** The crosstable: rows and columns in ranking order, one slot per cycle. */
export function CrosstableSheet({ sheet, labels, p }: Props) {
  if (sheet.swiss) return <SwissCrosstableSheet sheet={sheet} labels={labels} p={p} />;
  const { t } = p;
  const cell = "border border-gray-400 w-6 text-center tabular-nums";
  return (
    <>
      <PrintHeader
        header={sheet.header}
        title={afterRoundTitle("crosstable", sheet.afterRound, sheet.roundCount, p)}
        p={p}
      />
      <table className="text-[9.5pt]">
        <thead>
          <tr>
            <th className={`${th} ${num}`}>{t("print.columns.place")}</th>
            <th className={th}>{t("print.columns.name")}</th>
            <th className={`${th} ${num}`}>{t("print.columns.rating")}</th>
            {sheet.lines.map((l, i) => (
              <th key={l.player.id} colSpan={sheet.gamesPerPair} className={`${th} text-center`}>
                {labels?.[i] ?? i + 1}
              </th>
            ))}
            <th className={`${th} ${num}`}>{t("print.columns.points")}</th>
            {sheet.tiebreaks.map((tb) => (
              <th key={tb} className={`${th} ${num}`}>
                {t(`standings.tiebreakShort.${tb}`)}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {sheet.lines.map((l, row) => (
            <tr key={l.player.id}>
              <td className={`${td} ${num}`}>
                <Place place={l.place} placeTo={l.placeTo} final={isFinalSheet(sheet)} p={p} />
              </td>
              <td className={`${td} whitespace-nowrap`}>
                <span className="mr-1 tabular-nums">{labels?.[row] ?? row + 1}.</span>
                <PlayerName player={l.player} />
                {startNumberNote(l.player.startNumber, labels)}
                {(l.byes.length > 0 || l.absences.length > 0) && (
                  <span className="ml-2 text-[8pt]">
                    ({unpairedNote(t, "print", l.byes, l.absences)})
                  </span>
                )}
              </td>
              <td className={`${td} ${num}`}>{l.player.rating ?? ""}</td>
              {l.cells.map((slots, column) =>
                slots.map((game, slot) =>
                  column === row ? (
                    // biome-ignore lint/suspicious/noArrayIndexKey: fixed slots per cycle
                    <td key={`${column}-${slot}`} className={`${cell} bg-gray-500`} />
                  ) : (
                    <td
                      // biome-ignore lint/suspicious/noArrayIndexKey: fixed slots per cycle
                      key={`${column}-${slot}`}
                      className={`${cell} ${game?.color === "black" ? "bg-gray-200" : ""}`}
                    >
                      {game ? crossSymbol(game, t("standings.checkersMark")) : ""}
                    </td>
                  ),
                ),
              )}
              <td className={`${td} ${num} font-semibold`}>{formatPoints(l.points)}</td>
              {l.tiebreaks.map((v, i) => (
                <td key={sheet.tiebreaks[i]} className={`${td} ${num}`}>
                  {formatTiebreak(v)}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
      <p className="mt-3 text-[8.5pt]">{t("print.legend")}</p>
      {sheet.header.mixedGames && <p className="text-[8.5pt]">{t("standings.checkersLegend")}</p>}
      {sheet.tiebreaks.length > 0 && (
        <p className="mt-1 text-[8.5pt]">{tiebreakKey(t, sheet.tiebreaks)}</p>
      )}
      <AnnulledList players={sheet.annulled} p={p} />
    </>
  );
}

/** The Swiss crosstable: ranking order, one column per round ("12w1"). */
function SwissCrosstableSheet({ sheet, labels, p }: Props) {
  const { t } = p;
  const rounds = sheet.lines[0]?.rounds.map((c) => c.round) ?? [];
  const cell = "border border-gray-400 px-1 text-center tabular-nums whitespace-nowrap";
  return (
    <>
      <PrintHeader
        header={sheet.header}
        title={afterRoundTitle("crosstable", sheet.afterRound, sheet.roundCount, p)}
        p={p}
      />
      <table className="text-[9pt]">
        <thead>
          <tr>
            <th className={`${th} ${num}`}>{t("print.columns.place")}</th>
            <th className={th}>{t("print.columns.name")}</th>
            <th className={`${th} ${num}`}>{t("print.columns.rating")}</th>
            {rounds.map((round) => (
              <th key={round} className={`${th} text-center`}>
                {t("standings.swiss.round", { number: round })}
              </th>
            ))}
            <th className={`${th} ${num}`}>{t("print.columns.points")}</th>
            {sheet.tiebreaks.map((tb) => (
              <th key={tb} className={`${th} ${num}`}>
                {t(`standings.tiebreakShort.${tb}`)}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {sheet.lines.map((l, row) => (
            <tr key={l.player.id}>
              <td className={`${td} ${num}`}>
                <Place place={l.place} placeTo={l.placeTo} final={isFinalSheet(sheet)} p={p} />
              </td>
              <td className={`${td} whitespace-nowrap`}>
                <span className="mr-1 tabular-nums">{labels?.[row] ?? row + 1}.</span>
                <PlayerName player={l.player} />
                {startNumberNote(l.player.startNumber, labels)}
              </td>
              <td className={`${td} ${num}`}>{l.player.rating ?? ""}</td>
              {l.rounds.map((c) => (
                <td key={c.round} className={`${cell} ${c.color === "black" ? "bg-gray-200" : ""}`}>
                  {roundCellText(t, c)}
                </td>
              ))}
              <td className={`${td} ${num} font-semibold`}>{formatPoints(l.points)}</td>
              {l.tiebreaks.map((v, i) => (
                <td key={sheet.tiebreaks[i]} className={`${td} ${num}`}>
                  {formatTiebreak(v)}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
      <p className="mt-3 text-[8.5pt]">{t("standings.swiss.legend")}</p>
      {sheet.header.mixedGames && <p className="text-[8.5pt]">{t("standings.checkersLegend")}</p>}
      {sheet.tiebreaks.length > 0 && (
        <p className="mt-1 text-[8.5pt]">{tiebreakKey(t, sheet.tiebreaks)}</p>
      )}
      <AnnulledList players={sheet.annulled} p={p} />
    </>
  );
}
