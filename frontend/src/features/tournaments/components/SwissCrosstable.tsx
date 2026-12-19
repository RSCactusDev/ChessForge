import { cn } from "cn";
import { useTranslation } from "react-i18next";
import { PlayerName } from "@/components/PlayerName";
import type {
  Crosstable_Serialize as Crosstable,
  TournamentPlayer_Serialize as TournamentPlayer,
  TournamentPlayerId,
} from "@/lib/bindings";
import { formatPlace, formatPoints } from "@/lib/score";
import {
  formatTiebreak,
  hasCheckersGames,
  roundCellText,
  roundCellTitle,
  tiebreakKey,
} from "../standings";

type Props = {
  crosstable: Crosstable;
  players: ReadonlyMap<TournamentPlayerId, TournamentPlayer>;
  /** Row numbers, which opponents are referred to by (default 1, 2, 3…). */
  labels?: readonly number[];
};

/**
 * The Swiss crosstable: players in ranking order, one cell per round with the
 * opponent's row number, color and result (an n × n grid doesn't fit a big field).
 */
export function SwissCrosstable({ crosstable, players, labels }: Props) {
  const { t } = useTranslation();
  const rows = crosstable.rows;
  const rounds = rows[0]?.rounds.map((c) => c.round) ?? [];
  const tiebreaks = rows[0]?.standing.tiebreaks.map((s) => s.tiebreak) ?? [];
  const cellBase = "border px-1.5 py-1 text-center tabular-nums";

  return (
    <div className="overflow-x-auto">
      <table className="border-collapse text-sm">
        <thead>
          <tr className="text-muted-foreground">
            <th className={cn(cellBase, "font-medium")}>{t("standings.columns.place")}</th>
            <th className={cn(cellBase, "text-left font-medium")}>{t("standings.columns.name")}</th>
            {rounds.map((round) => (
              <th key={round} className={cn(cellBase, "min-w-12 font-medium")}>
                {t("standings.swiss.round", { number: round })}
              </th>
            ))}
            <th className={cn(cellBase, "font-medium")}>{t("standings.columns.points")}</th>
            {tiebreaks.map((tb) => (
              <th key={tb} className={cn(cellBase, "font-medium")}>
                <abbr title={t(`tournaments.tiebreak.${tb}`)} className="no-underline">
                  {t(`standings.tiebreakShort.${tb}`)}
                </abbr>
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows.map((row, r) => {
            const p = players.get(row.standing.player);
            return (
              <tr key={row.standing.player}>
                <td className={cellBase}>
                  {formatPlace(row.standing.place, row.standing.placeTo)}
                </td>
                <td className={cn(cellBase, "whitespace-nowrap text-left")}>
                  <span className="mr-1.5 text-muted-foreground">{labels?.[r] ?? r + 1}.</span>
                  {p && <PlayerName player={p} />}
                </td>
                {row.rounds.map((cell) => (
                  <td
                    key={cell.round}
                    className={cn(
                      cellBase,
                      "whitespace-nowrap",
                      cell.color === "black" && "bg-secondary",
                      cell.kind !== "game" && "text-muted-foreground",
                      cell.kind === "forfeit" && "italic",
                    )}
                    title={roundCellTitle(t, cell)}
                  >
                    {roundCellText(t, cell)}
                  </td>
                ))}
                <td className={cn(cellBase, "font-semibold")}>
                  {formatPoints(row.standing.points)}
                </td>
                {row.standing.tiebreaks.map((score) => (
                  <td key={score.tiebreak} className={cellBase}>
                    {formatTiebreak(score.value)}
                  </td>
                ))}
              </tr>
            );
          })}
        </tbody>
      </table>
      <p className="mt-2 text-muted-foreground text-xs">{t("standings.swiss.legend")}</p>
      {hasCheckersGames(rows.flatMap((r) => r.rounds)) && (
        <p className="mt-1 text-muted-foreground text-xs">{t("standings.checkersLegend")}</p>
      )}
      {tiebreaks.length > 0 && (
        <p className="mt-1 text-muted-foreground text-xs">{tiebreakKey(t, tiebreaks)}</p>
      )}
    </div>
  );
}
