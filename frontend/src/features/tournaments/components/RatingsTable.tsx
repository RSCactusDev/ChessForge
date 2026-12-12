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
  RatingReport_Serialize as RatingReport,
  TournamentPlayer_Serialize as TournamentPlayer,
  TournamentPlayerId,
} from "@/lib/bindings";
import { displayName } from "@/lib/names";
import { formatPoints } from "@/lib/score";
import { orderedPlayers } from "../lib";
import { formatChange, formatHundredths } from "../ratings";
import { KFactorEditor } from "./KFactorEditor";

type Props = {
  reports: RatingReport[];
  players: TournamentPlayer[];
  locale: string;
  busy: boolean;
  onSetK: (player: TournamentPlayerId, k: number | null) => void;
};

/** Each player's rating estimate, by start number, with their rated games on request. */
export function RatingsTable({ reports, players, locale, busy, onSetK }: Props) {
  const { t } = useTranslation();
  const [open, setOpen] = useState<Set<TournamentPlayerId>>(new Set());
  const byId = new Map(reports.map((r) => [r.player, r]));
  const names = new Map(players.map((p) => [p.id, displayName(p)]));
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
            <span className="sr-only">{t("ratings.columns.details")}</span>
          </TableHead>
          <TableHead className="w-12 text-right">{t("ratings.columns.startNumber")}</TableHead>
          <TableHead>{t("ratings.columns.name")}</TableHead>
          <TableHead className="text-right">{t("ratings.columns.rating")}</TableHead>
          <TableHead>{t("ratings.columns.k")}</TableHead>
          <TableHead className="text-right">{t("ratings.columns.games")}</TableHead>
          <TableHead className="text-right">{t("ratings.columns.score")}</TableHead>
          <TableHead className="text-right">{t("ratings.columns.expected")}</TableHead>
          <TableHead className="text-right">{t("ratings.columns.change")}</TableHead>
          <TableHead className="text-right">{t("ratings.columns.performance")}</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {orderedPlayers(players).map((p) => {
          const report = byId.get(p.id);
          if (!report) return null;
          const name = displayName(p);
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
                    aria-label={t(expanded ? "ratings.hideGames" : "ratings.showGames", { name })}
                    onClick={() => toggle(p.id)}
                  >
                    {expanded ? <ChevronDown /> : <ChevronRight />}
                  </Button>
                </TableCell>
                <TableCell className="text-right tabular-nums">{p.startNumber}</TableCell>
                <TableCell className="font-medium">{name}</TableCell>
                <TableCell className="text-right tabular-nums">
                  {report.rating ?? (
                    <span className="text-muted-foreground">{t("ratings.unrated")}</span>
                  )}
                  {report.usesStandardRating && (
                    <span
                      className="block text-muted-foreground text-xs"
                      title={t("ratings.standardRatingHint")}
                    >
                      {t("ratings.standardRating")}
                    </span>
                  )}
                </TableCell>
                <TableCell>
                  <KFactorEditor
                    report={report}
                    name={name}
                    busy={busy}
                    onSet={(k) => onSetK(p.id, k)}
                  />
                </TableCell>
                <TableCell className="text-right tabular-nums">{report.games.length}</TableCell>
                <TableCell className="text-right tabular-nums">
                  {formatPoints(report.score)}
                </TableCell>
                <TableCell className="text-right tabular-nums">
                  {formatHundredths(report.expected, locale)}
                </TableCell>
                <TableCell className="text-right font-semibold tabular-nums">
                  {report.change === null ? "—" : formatChange(report.change, locale)}
                </TableCell>
                <TableCell className="text-right tabular-nums">
                  {report.performance ?? "—"}
                </TableCell>
              </TableRow>
              {expanded && (
                <TableRow className="hover:bg-transparent">
                  <TableCell />
                  <TableCell colSpan={9}>
                    {report.games.length === 0 ? (
                      <p className="text-muted-foreground text-sm">{t("ratings.noGames")}</p>
                    ) : (
                      <table className="text-sm">
                        <thead className="text-muted-foreground">
                          <tr>
                            {(
                              [
                                "round",
                                "opponent",
                                "opponentRating",
                                "score",
                                "expected",
                                "change",
                              ] as const
                            ).map((c) => (
                              <th
                                key={c}
                                className={
                                  c === "opponent"
                                    ? "px-2 py-1 text-left font-medium"
                                    : "px-2 py-1 text-right font-medium"
                                }
                              >
                                {t(`ratings.gameColumns.${c}`)}
                              </th>
                            ))}
                          </tr>
                        </thead>
                        <tbody className="tabular-nums">
                          {report.games.map((g) => (
                            <tr key={g.round}>
                              <td className="px-2 py-1 text-right">{g.round}</td>
                              <td className="px-2 py-1">{names.get(g.opponent)}</td>
                              <td className="px-2 py-1 text-right">{g.opponentRating}</td>
                              <td className="px-2 py-1 text-right">{formatPoints(g.score)}</td>
                              <td className="px-2 py-1 text-right">
                                {formatHundredths(g.expected, locale)}
                              </td>
                              <td className="px-2 py-1 text-right">
                                {g.change === null ? "—" : formatHundredths(g.change, locale, true)}
                              </td>
                            </tr>
                          ))}
                        </tbody>
                      </table>
                    )}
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
