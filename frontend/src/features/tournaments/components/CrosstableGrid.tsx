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
  cellSlots,
  crossSymbol,
  formatTiebreak,
  hasCheckersGames,
  tiebreakKey,
  unpairedNote,
} from "../standings";

type Props = {
  /** Row and column numbers (default 1, 2, 3…, the ranking order). */
  labels?: readonly number[];
  crosstable: Crosstable;
  players: ReadonlyMap<TournamentPlayerId, TournamentPlayer>;
  /** Rounds in one cycle, to place double round-robin games in their slot. */
  roundsPerCycle: number;
};

/** Every result between ranked players; rows and columns in ranking order. */
export function CrosstableGrid({ crosstable, players, roundsPerCycle, labels }: Props) {
  const { t } = useTranslation();
  const slots = crosstable.gamesPerPair;
  const rows = crosstable.rows;
  const tiebreaks = rows[0]?.standing.tiebreaks.map((s) => s.tiebreak) ?? [];
  const cellBase = "border px-1.5 py-1 text-center tabular-nums";

  return (
    <div className="overflow-x-auto">
      <table className="border-collapse text-sm">
        <thead>
          <tr className="text-muted-foreground">
            <th className={cn(cellBase, "font-medium")}>{t("standings.columns.place")}</th>
            <th className={cn(cellBase, "text-left font-medium")}>{t("standings.columns.name")}</th>
            {rows.map((_, i) => (
              <th
                // biome-ignore lint/suspicious/noArrayIndexKey: columns are positions
                key={i}
                colSpan={slots}
                className={cn(cellBase, "min-w-8 font-medium")}
              >
                {labels?.[i] ?? i + 1}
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
                  {(row.byes.length > 0 || row.absences.length > 0) && (
                    <span className="ml-2 text-muted-foreground text-xs">
                      {unpairedNote(t, "standings", row.byes, row.absences)}
                    </span>
                  )}
                </td>
                {row.cells.map((games, c) =>
                  c === r ? (
                    <td
                      // biome-ignore lint/suspicious/noArrayIndexKey: cells are positions
                      key={c}
                      colSpan={slots}
                      className={cn(cellBase, "bg-muted-foreground/60")}
                      aria-hidden
                    />
                  ) : (
                    cellSlots(games, slots, roundsPerCycle).map((game, s) => (
                      <td
                        // biome-ignore lint/suspicious/noArrayIndexKey: slots are positions
                        key={`${c}-${s}`}
                        className={cn(cellBase, game?.color === "black" && "bg-secondary")}
                        title={
                          game
                            ? t("standings.gameTitle", {
                                round: game.round,
                                color: t(`standings.color.${game.color}`),
                              })
                            : undefined
                        }
                      >
                        {game ? crossSymbol(game, t("standings.checkersMark")) : ""}
                      </td>
                    ))
                  ),
                )}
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
      <p className="mt-2 text-muted-foreground text-xs">{t("standings.legend")}</p>
      {hasCheckersGames(crosstable.rows.flatMap((r) => r.cells.flat())) && (
        <p className="mt-1 text-muted-foreground text-xs">{t("standings.checkersLegend")}</p>
      )}
      {tiebreaks.length > 0 && (
        <p className="mt-1 text-muted-foreground text-xs">{tiebreakKey(t, tiebreaks)}</p>
      )}
    </div>
  );
}
