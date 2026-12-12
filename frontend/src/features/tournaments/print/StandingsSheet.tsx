import type { PrintT } from "@/components/print/usePrintT";
import type { StandingsSheet_Serialize as Sheet } from "@/lib/bindings";
import { formatPlace, formatPoints } from "@/lib/score";
import { formatChange } from "../ratings";
import { formatTiebreak } from "../standings";
import { num, PlayerName, td, th } from "./cells";
import { PrintHeader } from "./PrintHeader";

type Props = { sheet: Sheet; withRatingChange: boolean; p: PrintT };

/** Title for standings and crosstable printouts. */
export function afterRoundTitle(
  kind: "standings" | "crosstable",
  afterRound: number,
  roundCount: number,
  { t }: PrintT,
): string {
  if (afterRound === 0) return t("print.standingsBefore");
  if (afterRound === roundCount) {
    return t(kind === "standings" ? "print.standingsFinal" : "print.crosstableFinal");
  }
  return t(kind === "standings" ? "print.standingsAfter" : "print.crosstableAfter", {
    number: afterRound,
  });
}

export function StandingsSheet({ sheet, withRatingChange, p }: Props) {
  const { t, locale } = p;
  return (
    <>
      <PrintHeader
        header={sheet.header}
        title={afterRoundTitle("standings", sheet.afterRound, sheet.roundCount, p)}
        p={p}
      />
      <table className="w-full">
        <thead>
          <tr>
            <th className={`${th} ${num}`}>{t("print.columns.place")}</th>
            <th className={`${th} ${num}`}>{t("print.columns.startNumber")}</th>
            <th className={th}>{t("print.columns.name")}</th>
            <th className={`${th} ${num}`}>{t("print.columns.rating")}</th>
            <th className={`${th} ${num}`}>{t("print.columns.points")}</th>
            {sheet.tiebreaks.map((tb) => (
              <th key={tb} className={`${th} ${num}`} title={t(`tournaments.tiebreak.${tb}`)}>
                {t(`standings.tiebreakShort.${tb}`)}
              </th>
            ))}
            {withRatingChange && (
              <th className={`${th} ${num}`}>{t("print.columns.ratingChange")}</th>
            )}
          </tr>
        </thead>
        <tbody>
          {sheet.lines.map((l) => (
            <tr key={l.player.id}>
              <td className={`${td} ${num}`}>{formatPlace(l.place, l.placeTo)}</td>
              <td className={`${td} ${num}`}>{l.player.startNumber}</td>
              <td className={td}>
                <PlayerName player={l.player} />
                {l.withdrawn && <span className="ml-2 text-[9pt]">({t("print.withdrawn")})</span>}
              </td>
              <td className={`${td} ${num}`}>{l.player.rating ?? ""}</td>
              <td className={`${td} ${num} font-semibold`}>{formatPoints(l.points)}</td>
              {l.tiebreaks.map((v, i) => (
                <td key={sheet.tiebreaks[i]} className={`${td} ${num}`}>
                  {formatTiebreak(v)}
                </td>
              ))}
              {withRatingChange && (
                <td className={`${td} ${num}`}>
                  {l.ratingChange === null ? "—" : formatChange(l.ratingChange, locale)}
                </td>
              )}
            </tr>
          ))}
        </tbody>
      </table>
      <AnnulledList players={sheet.annulled} p={p} />
    </>
  );
}

export function AnnulledList({ players, p: { t } }: { players: Sheet["annulled"]; p: PrintT }) {
  if (players.length === 0) return null;
  return (
    <section className="mt-4">
      <p className="font-semibold">{t("print.annulled")}</p>
      <ul>
        {players.map((player) => (
          <li key={player.id}>
            {player.startNumber}. <PlayerName player={player} />
          </li>
        ))}
      </ul>
    </section>
  );
}
