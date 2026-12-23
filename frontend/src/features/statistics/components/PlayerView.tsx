import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { Link } from "react-router";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import type { PlayerStatistics_Serialize as PlayerStatistics, WinDrawLoss } from "@/lib/bindings";
import { formatDay } from "@/lib/formatDay";
import { displayName } from "@/lib/names";
import { formatPlace, formatPoints } from "@/lib/score";
import { formatShare, halfPoints, type StatisticsFilter, statisticsPath } from "../lib";
import { Medals } from "./PlayersList";
import { Tile } from "./Tile";

type Props = {
  statistics: PlayerStatistics;
  filter: StatisticsFilter;
  locale: string;
  /** The rating over time (from the local ratings), shown under the totals. */
  children?: ReactNode;
};

/** One player: totals, results by color, opponents and tournaments. */
export function PlayerView({ statistics, filter, locale, children }: Props) {
  const { t } = useTranslation();
  const { totals, opponents, tournaments } = statistics;
  return (
    <div className="grid gap-6">
      <dl className="flex flex-wrap gap-3">
        <Tile label={t("statistics.columns.tournaments")} value={totals.tournaments} />
        <Tile label={t("statistics.columns.games")} value={totals.games} />
        <Tile
          label={t("statistics.columns.score")}
          value={formatShare(totals.scorePercent, 100, locale)}
        />
        <div className="grid min-w-32 gap-1 rounded-md border px-4 py-3">
          <dt className="text-muted-foreground text-sm">{t("statistics.columns.medals")}</dt>
          <dd className="font-semibold text-xl">
            <Medals totals={totals} />
          </dd>
        </div>
      </dl>

      <Section title={t("statistics.byColor")}>
        <Records
          first={t("statistics.color")}
          locale={locale}
          rows={[
            { key: "white", name: t("statistics.white"), record: totals.white },
            { key: "black", name: t("statistics.black"), record: totals.black },
            { key: "total", name: t("statistics.total"), record: totals.total },
          ]}
        />
      </Section>

      {children}

      <Section title={t("statistics.opponents")}>
        <Records
          first={t("statistics.opponent")}
          locale={locale}
          rows={opponents.map((o) => ({
            key: String(o.opponent),
            name: (
              <Link to={statisticsPath(filter, o.opponent)} className="hover:underline">
                {displayName(o)}
              </Link>
            ),
            record: o.record,
          }))}
        />
      </Section>

      <Section title={t("nav.tournaments")}>
        <Table className="max-w-4xl">
          <TableHeader>
            <TableRow>
              <TableHead className="w-32">{t("statistics.date")}</TableHead>
              <TableHead>{t("statistics.tournament")}</TableHead>
              <TableHead className="text-right">{t("statistics.place")}</TableHead>
              <TableHead className="text-right">{t("statistics.points")}</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {tournaments.map((p) => (
              <TableRow key={p.tournament}>
                <TableCell className="tabular-nums">{formatDay(p.endDate, locale)}</TableCell>
                <TableCell>
                  <Link to={`/tournaments/${p.tournament}/standings`} className="hover:underline">
                    {p.name}
                  </Link>
                  {!p.finished && (
                    <span className="ml-2 text-muted-foreground text-xs">
                      {t("statistics.running")}
                    </span>
                  )}
                </TableCell>
                <TableCell className="text-right tabular-nums">
                  {p.place === null ? "—" : formatPlace(p.place, p.placeTo ?? p.place)}
                </TableCell>
                <TableCell className="text-right tabular-nums">
                  {formatPoints(halfPoints(p.record))}/{gamesOf(p.record)}
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </Section>
    </div>
  );
}

const gamesOf = (r: WinDrawLoss) => r.wins + r.draws + r.losses;

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="grid gap-2">
      <h2 className="font-semibold text-lg">{title}</h2>
      {children}
    </section>
  );
}

type RecordRow = { key: string; name: ReactNode; record: WinDrawLoss };

/** Games, wins, draws, losses and points, one row each. */
function Records({ first, rows, locale }: { first: string; rows: RecordRow[]; locale: string }) {
  const { t } = useTranslation();
  return (
    <Table className="max-w-4xl">
      <TableHeader>
        <TableRow>
          <TableHead>{first}</TableHead>
          {(["games", "wins", "draws", "losses", "score"] as const).map((c) => (
            <TableHead key={c} className="w-28 text-right">
              {t(`statistics.columns.${c}`)}
            </TableHead>
          ))}
        </TableRow>
      </TableHeader>
      <TableBody>
        {rows.map(({ key, name, record }) => {
          const games = gamesOf(record);
          return (
            <TableRow key={key}>
              <TableCell className="font-medium">{name}</TableCell>
              <TableCell className="text-right tabular-nums">{games}</TableCell>
              <TableCell className="text-right tabular-nums">{record.wins}</TableCell>
              <TableCell className="text-right tabular-nums">{record.draws}</TableCell>
              <TableCell className="text-right tabular-nums">{record.losses}</TableCell>
              <TableCell className="text-right tabular-nums">
                {games === 0 ? "—" : formatShare(halfPoints(record), 2 * games, locale)}
              </TableCell>
            </TableRow>
          );
        })}
      </TableBody>
    </Table>
  );
}
