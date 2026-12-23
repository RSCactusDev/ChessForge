import { useTranslation } from "react-i18next";
import { Link } from "react-router";
import type { ClubStatistics, PlayerTotals } from "@/lib/bindings";
import { displayName } from "@/lib/names";
import { formatPoints } from "@/lib/score";
import { formatShare, halfPoints, type StatisticsFilter, statisticsPath } from "../lib";

const LISTS = ["wins", "score", "games", "tournaments"] as const;

type Props = { statistics: ClubStatistics; filter: StatisticsFilter; locale: string };

/** Who won, scored and played the most. A name opens that player. */
export function TopLists({ statistics, filter, locale }: Props) {
  const { t } = useTranslation();
  const players = new Map(statistics.players.map((p) => [p.player, p]));
  const value = (list: (typeof LISTS)[number], p: PlayerTotals) => {
    if (list === "wins") return String(p.gold);
    if (list === "score")
      return `${formatShare(p.scorePercent, 100, locale)} (${formatPoints(halfPoints(p.total))}/${p.games})`;
    return String(p[list]);
  };
  return (
    <div className="grid gap-4 md:grid-cols-2 2xl:grid-cols-4">
      {LISTS.map((list) => (
        <section key={list} aria-labelledby={`top-${list}`} className="rounded-md border p-4">
          <h2 id={`top-${list}`} className="font-semibold">
            {t(`statistics.top.${list}`)}
          </h2>
          {list === "score" && (
            <p className="text-muted-foreground text-xs">
              {t("statistics.top.scoreHint", { min: statistics.minGamesForScore })}
            </p>
          )}
          {statistics.top[list].length === 0 ? (
            <p className="pt-2 text-muted-foreground text-sm">{t("statistics.top.none")}</p>
          ) : (
            <ol className="grid gap-1 pt-2 text-sm">
              {statistics.top[list].map((id) => {
                const p = players.get(id);
                return (
                  p && (
                    <li key={id} className="flex justify-between gap-3">
                      <Link to={statisticsPath(filter, id)} className="truncate hover:underline">
                        {displayName(p)}
                      </Link>
                      <span className="shrink-0 font-medium tabular-nums">{value(list, p)}</span>
                    </li>
                  )
                );
              })}
            </ol>
          )}
        </section>
      ))}
    </div>
  );
}
