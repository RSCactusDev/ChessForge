import { useTranslation } from "react-i18next";
import { PlayerName } from "@/components/PlayerName";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import type {
  CategoryPlace,
  Crosstable_Serialize as Crosstable,
  Tiebreak,
  TimeControl,
  TournamentPlayer_Serialize as TournamentPlayer,
  TournamentPlayerId,
} from "@/lib/bindings";
import type { LocalStandings } from "@/lib/localStanding";
import { formatPlace, formatPoints } from "@/lib/score";
import { ratingFor } from "../lib";
import { formatChange } from "../ratings";
import { formatTiebreak, medalFor, tiebreakKey } from "../standings";

type Props = {
  crosstable: Crosstable;
  players: ReadonlyMap<TournamentPlayerId, TournamentPlayer>;
  tiebreaks: readonly Tiebreak[];
  timeControl: TimeControl;
  /** Final standings with medals on: 🥇🥈🥉 next to the first three places. */
  medals?: boolean;
  /** Players withdrawn with their remaining games forfeited (still ranked). */
  withdrawn: ReadonlySet<TournamentPlayerId>;
  /** Rating change per player (`null` = unrated); the column shows only when given. */
  ratingChanges?: ReadonlyMap<TournamentPlayerId, number | null>;
  /** Local rating after the tournament and its change; the columns show only when given. */
  localRatings?: LocalStandings;
  /** Chess + checkers: local checkers ratings, shown beside the chess rating. */
  checkersRatings?: ReadonlyMap<TournamentPlayerId, number>;
  /** Local ratings before the tournament, shown beside the FIDE rating when given. */
  localBefore?: ReadonlyMap<TournamentPlayerId, number>;
  /** Only these players, with their places among themselves and the overall place beside. */
  category?: readonly CategoryPlace[];
  locale: string;
};

/** Ranking with points and tiebreaks in the tournament's order. */
export function StandingsTable({
  crosstable,
  players,
  tiebreaks,
  timeControl,
  withdrawn,
  ratingChanges,
  localRatings,
  checkersRatings,
  localBefore,
  locale,
  medals,
  category,
}: Props) {
  const { t } = useTranslation();
  const inCategory = category && new Map(category.map((c) => [c.player, c]));
  const rows = crosstable.rows.filter(
    ({ standing }) => !inCategory || inCategory.has(standing.player),
  );
  return (
    <div>
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead className="w-14 text-right">{t("standings.columns.place")}</TableHead>
            {inCategory && (
              <TableHead className="w-20 text-right" title={t("standings.category.overallHint")}>
                {t("standings.category.overall")}
              </TableHead>
            )}
            <TableHead className="w-12 text-right">{t("standings.columns.startNumber")}</TableHead>
            <TableHead>{t("standings.columns.name")}</TableHead>
            <TableHead className="text-right">
              {checkersRatings ? t("tournaments.ratingChess") : t("standings.columns.rating")}
            </TableHead>
            {checkersRatings && (
              <TableHead className="text-right" title={t("tournaments.ratingCheckersHint")}>
                {t("tournaments.ratingCheckers")}
              </TableHead>
            )}
            {localBefore && (
              <TableHead className="text-right" title={t("tournaments.localBeforeHint")}>
                {t("tournaments.localBefore")}
              </TableHead>
            )}
            <TableHead className="text-right">{t("standings.columns.points")}</TableHead>
            {tiebreaks.map((tb) => (
              <TableHead key={tb} className="text-right">
                <abbr title={t(`tournaments.tiebreak.${tb}`)} className="no-underline">
                  {t(`standings.tiebreakShort.${tb}`)}
                </abbr>
              </TableHead>
            ))}
            {ratingChanges && (
              <TableHead className="text-right">{t("ratings.changeColumn")}</TableHead>
            )}
            {localRatings && (
              <>
                <TableHead className="text-right">
                  <abbr title={t("localRatings.standingsHint")} className="no-underline">
                    {t("localRatings.ratingColumn")}
                  </abbr>
                </TableHead>
                <TableHead className="text-right">{t("localRatings.changeColumn")}</TableHead>
              </>
            )}
          </TableRow>
        </TableHeader>
        <TableBody>
          {rows.map(({ standing }) => {
            const { place, placeTo } = inCategory?.get(standing.player) ?? standing;
            const p = players.get(standing.player);
            const change = ratingChanges?.get(standing.player);
            const local = localRatings?.get(standing.player);
            return (
              <TableRow key={standing.player}>
                <TableCell className="whitespace-nowrap text-right tabular-nums">
                  {medals && medalFor(place) && (
                    <span className="mr-1" role="img" aria-label={t(`settings.medal${place}`)}>
                      {medalFor(place)}
                    </span>
                  )}
                  {formatPlace(place, placeTo)}
                </TableCell>
                {inCategory && (
                  <TableCell className="whitespace-nowrap text-right text-muted-foreground tabular-nums">
                    {formatPlace(standing.place, standing.placeTo)}
                  </TableCell>
                )}
                <TableCell className="text-right tabular-nums">{p?.startNumber}</TableCell>
                <TableCell className="font-medium">
                  {p && <PlayerName player={p} />}
                  {withdrawn.has(standing.player) && (
                    <span className="ml-2 font-normal text-muted-foreground text-xs">
                      ({t("standings.withdrawn")})
                    </span>
                  )}
                </TableCell>
                <TableCell className="text-right tabular-nums">
                  {p && ratingFor(p, timeControl)}
                </TableCell>
                {checkersRatings && (
                  <TableCell className="text-right tabular-nums">
                    {checkersRatings.get(standing.player)}
                  </TableCell>
                )}
                {localBefore && (
                  <TableCell className="text-right tabular-nums">
                    {localBefore.get(standing.player)}
                  </TableCell>
                )}
                <TableCell className="text-right font-semibold tabular-nums">
                  {formatPoints(standing.points)}
                </TableCell>
                {standing.tiebreaks.map((score) => (
                  <TableCell key={score.tiebreak} className="text-right tabular-nums">
                    {formatTiebreak(score.value)}
                  </TableCell>
                ))}
                {ratingChanges && (
                  <TableCell className="text-right tabular-nums">
                    {change == null ? "—" : formatChange(change, locale)}
                  </TableCell>
                )}
                {localRatings && (
                  <>
                    <TableCell className="text-right tabular-nums">{local?.after ?? "—"}</TableCell>
                    <TableCell className="text-right tabular-nums">
                      {local ? formatChange(local.change, locale) : "—"}
                    </TableCell>
                  </>
                )}
              </TableRow>
            );
          })}
        </TableBody>
      </Table>
      {tiebreaks.length > 0 && (
        <p className="mt-2 text-muted-foreground text-xs">{tiebreakKey(t, tiebreaks)}</p>
      )}
    </div>
  );
}
