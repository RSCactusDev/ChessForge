import { ChevronDown, ChevronRight } from "lucide-react";
import { Fragment, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import type {
  LocalRatingReport_Serialize as LocalRatingReport,
  TournamentPlayerId,
} from "@/lib/bindings";
import { formatChange, formatHundredths } from "@/lib/ratingFormat";
import { formatPoints } from "@/lib/score";
import { GamesTable } from "./GamesTable";

/** A tournament entry as the page lists it, in start-number order. */
export type ReportPlayer = { id: TournamentPlayerId; startNumber: number | null; name: string };

type Props = { reports: LocalRatingReport[]; players: ReportPlayer[]; locale: string };

/** One tournament's local rating changes, with the games behind each on request. */
export function LocalReportTable({ reports, players, locale }: Props) {
  const { t } = useTranslation();
  const [open, setOpen] = useState<Set<TournamentPlayerId>>(new Set());
  const byId = new Map(reports.map((r) => [r.player, r]));
  const names = new Map(players.map((p) => [p.id, p.name]));
  const toggle = (id: TournamentPlayerId) =>
    setOpen((current) => {
      const next = new Set(current);
      if (!next.delete(id)) next.add(id);
      return next;
    });

  return (
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead className="w-8">
            <span className="sr-only">{t("localRatings.columns.games")}</span>
          </TableHead>
          <TableHead className="w-12 text-right">{t("ratings.columns.startNumber")}</TableHead>
          <TableHead>{t("ratings.columns.name")}</TableHead>
          <TableHead className="text-right">{t("localRatings.historyColumns.before")}</TableHead>
          <TableHead className="text-right">{t("localRatings.historyColumns.k")}</TableHead>
          <TableHead className="text-right">{t("ratings.columns.games")}</TableHead>
          <TableHead className="text-right">{t("ratings.columns.score")}</TableHead>
          <TableHead className="text-right">{t("ratings.columns.expected")}</TableHead>
          <TableHead className="text-right">{t("ratings.columns.change")}</TableHead>
          <TableHead className="text-right">{t("localRatings.historyColumns.after")}</TableHead>
          <TableHead className="text-right">{t("ratings.columns.performance")}</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {players.map((p) => {
          const report = byId.get(p.id);
          if (!report) return null;
          const expanded = open.has(p.id);
          return (
            <Fragment key={p.id}>
              <TableRow className="align-top">
                <TableCell>
                  <Button
                    variant="ghost"
                    size="icon"
                    className="size-7"
                    aria-expanded={expanded}
                    aria-label={t(expanded ? "ratings.hideGames" : "ratings.showGames", {
                      name: p.name,
                    })}
                    onClick={() => toggle(p.id)}
                  >
                    {expanded ? <ChevronDown /> : <ChevronRight />}
                  </Button>
                </TableCell>
                <TableCell className="text-right tabular-nums">{p.startNumber}</TableCell>
                <TableCell className="font-medium">{p.name}</TableCell>
                <TableCell className="text-right tabular-nums">
                  {report.before}
                  {report.first && (
                    <span
                      className="block text-muted-foreground text-xs"
                      title={t(
                        report.startFromFide ? "localRatings.startFide" : "localRatings.startClub",
                      )}
                    >
                      {t(report.startFromFide ? "localRatings.newFide" : "localRatings.newClub")}
                    </span>
                  )}
                </TableCell>
                <TableCell
                  className="text-right tabular-nums"
                  title={t("localRatings.kHint", { games: report.gamesBefore })}
                >
                  {report.kFactor}
                  {report.kFactor !== report.kFactorBeforeCap && (
                    <span className="block text-muted-foreground text-xs">
                      {t("localRatings.capped", { k: report.kFactorBeforeCap })}
                    </span>
                  )}
                </TableCell>
                <TableCell className="text-right tabular-nums">{report.games.length}</TableCell>
                <TableCell className="text-right tabular-nums">
                  {formatPoints(report.score)}
                </TableCell>
                <TableCell className="text-right tabular-nums">
                  {formatHundredths(report.expected, locale)}
                </TableCell>
                <TableCell className="text-right font-semibold tabular-nums">
                  {formatChange(report.change, locale)}
                </TableCell>
                <TableCell className="text-right tabular-nums">{report.after}</TableCell>
                <TableCell className="text-right tabular-nums">
                  {report.performance ?? "—"}
                </TableCell>
              </TableRow>
              {expanded && (
                <TableRow className="hover:bg-transparent">
                  <TableCell />
                  <TableCell colSpan={10}>
                    <GamesTable games={report.games} names={names} locale={locale} />
                  </TableCell>
                </TableRow>
              )}
            </Fragment>
          );
        })}
      </TableBody>
    </Table>
  );
}
