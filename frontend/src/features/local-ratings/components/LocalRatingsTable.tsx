import { ChevronDown, ChevronRight } from "lucide-react";
import { Fragment, useState } from "react";
import { useTranslation } from "react-i18next";
import { Link } from "react-router";
import { Button } from "@/components/ui/button";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import type { LocalRating_Serialize as LocalRating, PlayerId } from "@/lib/bindings";
import { formatDay } from "@/lib/formatDay";
import { displayName } from "@/lib/names";
import { formatChange, formatHundredths } from "@/lib/ratingFormat";
import { formatPoints } from "@/lib/score";
import { lastChange } from "../lib";

type Props = { lines: LocalRating[]; locale: string };

/** The club's local rating list (highest first), each player's history on request. */
export function LocalRatingsTable({ lines, locale }: Props) {
  const { t } = useTranslation();
  const [open, setOpen] = useState<Set<PlayerId>>(new Set());
  const toggle = (id: PlayerId) =>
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
            <span className="sr-only">{t("localRatings.columns.history")}</span>
          </TableHead>
          <TableHead className="w-12 text-right">{t("localRatings.columns.rank")}</TableHead>
          <TableHead>{t("localRatings.columns.name")}</TableHead>
          <TableHead className="text-right">{t("localRatings.columns.rating")}</TableHead>
          <TableHead className="text-right">{t("localRatings.columns.games")}</TableHead>
          <TableHead className="text-right">{t("localRatings.columns.start")}</TableHead>
          <TableHead className="text-right">{t("localRatings.columns.lastChange")}</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {lines.map((line, i) => {
          const name = displayName(line);
          const expanded = open.has(line.player);
          const change = lastChange(line);
          return (
            <Fragment key={line.player}>
              <TableRow>
                <TableCell>
                  <Button
                    variant="ghost"
                    size="icon"
                    className="size-7"
                    aria-expanded={expanded}
                    aria-label={t(
                      expanded ? "localRatings.hideHistory" : "localRatings.showHistory",
                      { name },
                    )}
                    onClick={() => toggle(line.player)}
                  >
                    {expanded ? <ChevronDown /> : <ChevronRight />}
                  </Button>
                </TableCell>
                <TableCell className="text-right tabular-nums">{i + 1}</TableCell>
                <TableCell className="font-medium">{name}</TableCell>
                <TableCell className="text-right font-semibold tabular-nums">
                  {line.rating}
                </TableCell>
                <TableCell className="text-right tabular-nums">{line.games}</TableCell>
                <TableCell
                  className="text-right tabular-nums"
                  title={t(
                    line.startFromFide ? "localRatings.startFide" : "localRatings.startClub",
                  )}
                >
                  {line.start}
                  <span className="ml-1 text-muted-foreground text-xs">
                    {t(line.startFromFide ? "localRatings.fide" : "localRatings.club")}
                  </span>
                </TableCell>
                <TableCell className="text-right tabular-nums">
                  {change === null ? "—" : formatChange(change, locale)}
                </TableCell>
              </TableRow>
              {expanded && (
                <TableRow className="hover:bg-transparent">
                  <TableCell />
                  <TableCell colSpan={6}>
                    <table className="text-sm">
                      <thead className="text-muted-foreground">
                        <tr>
                          {(
                            [
                              "date",
                              "tournament",
                              "before",
                              "games",
                              "score",
                              "expected",
                              "k",
                              "change",
                              "after",
                              "performance",
                            ] as const
                          ).map((c) => (
                            <th
                              key={c}
                              className={
                                c === "tournament" || c === "date"
                                  ? "px-2 py-1 text-left font-medium"
                                  : "px-2 py-1 text-right font-medium"
                              }
                            >
                              {t(`localRatings.historyColumns.${c}`)}
                            </th>
                          ))}
                        </tr>
                      </thead>
                      <tbody className="tabular-nums">
                        {line.history.map((e) => (
                          <tr key={e.tournament}>
                            <td className="px-2 py-1">{formatDay(e.endDate, locale)}</td>
                            <td className="px-2 py-1">
                              <Link to={`/tournaments/${e.tournament}`} className="hover:underline">
                                {e.name}
                              </Link>
                            </td>
                            <td className="px-2 py-1 text-right">{e.report.before}</td>
                            <td className="px-2 py-1 text-right">{e.report.games.length}</td>
                            <td className="px-2 py-1 text-right">{formatPoints(e.report.score)}</td>
                            <td className="px-2 py-1 text-right">
                              {formatHundredths(e.report.expected, locale)}
                            </td>
                            <td className="px-2 py-1 text-right">{e.report.kFactor}</td>
                            <td className="px-2 py-1 text-right font-medium">
                              {formatChange(e.report.change, locale)}
                            </td>
                            <td className="px-2 py-1 text-right">{e.report.after}</td>
                            <td className="px-2 py-1 text-right">{e.report.performance ?? "—"}</td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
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
