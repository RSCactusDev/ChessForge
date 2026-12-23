import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Link } from "react-router";
import { Input } from "@/components/ui/input";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import type { PlayerTotals } from "@/lib/bindings";
import { displayName, matchesWords } from "@/lib/names";
import { formatShare, type StatisticsFilter, statisticsPath } from "../lib";

const COLUMNS = ["tournaments", "games", "wins", "draws", "losses", "score", "medals"] as const;

type Props = { players: readonly PlayerTotals[]; filter: StatisticsFilter; locale: string };

/** Everyone who played, with a search; a name opens that player. */
export function PlayersList({ players, filter, locale }: Props) {
  const { t } = useTranslation();
  const [search, setSearch] = useState("");
  const shown = players.filter((p) => matchesWords([p.surname, p.firstName], search));
  return (
    <section className="grid gap-3" aria-labelledby="players-title">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h2 id="players-title" className="font-semibold text-lg">
          {t("statistics.players")}
        </h2>
        <Input
          type="search"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder={t("statistics.search")}
          aria-label={t("statistics.search")}
          className="w-64"
        />
      </div>
      {shown.length === 0 ? (
        <p className="text-muted-foreground text-sm">{t("statistics.noMatch")}</p>
      ) : (
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>{t("statistics.columns.player")}</TableHead>
              {COLUMNS.map((c) => (
                <TableHead key={c} className="text-right">
                  {t(`statistics.columns.${c}`)}
                </TableHead>
              ))}
            </TableRow>
          </TableHeader>
          <TableBody>
            {shown.map((p) => (
              <TableRow key={p.player}>
                <TableCell className="font-medium">
                  <Link to={statisticsPath(filter, p.player)} className="hover:underline">
                    {displayName(p)}
                  </Link>
                </TableCell>
                {[
                  p.tournaments,
                  p.games,
                  p.total.wins,
                  p.total.draws,
                  p.total.losses,
                  formatShare(p.scorePercent, 100, locale),
                ].map((value, i) => (
                  <TableCell key={COLUMNS[i]} className="text-right tabular-nums">
                    {value}
                  </TableCell>
                ))}
                <TableCell className="text-right">
                  <Medals totals={p} />
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      )}
    </section>
  );
}

/** "🥇 2 🥉 1", or a dash without medals. */
export function Medals({ totals }: { totals: PlayerTotals }) {
  const { t } = useTranslation();
  const medals = (
    [
      ["🥇", 1, totals.gold],
      ["🥈", 2, totals.silver],
      ["🥉", 3, totals.bronze],
    ] as const
  ).filter(([, , count]) => count > 0);
  if (medals.length === 0) return <>—</>;
  return (
    <span className="inline-flex gap-2 whitespace-nowrap tabular-nums">
      {medals.map(([medal, place, count]) => (
        <span key={place}>
          <span role="img" aria-label={t(`settings.medal${place}`)}>
            {medal}
          </span>{" "}
          {count}
        </span>
      ))}
    </span>
  );
}
