import { useTranslation } from "react-i18next";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import type { MarathonStandings } from "@/lib/bindings";
import { displayName } from "@/lib/names";
import { formatPlace, formatPoints } from "@/lib/score";
import { stagePlace, stageScore } from "../lib";

/**
 * One row per player: place, name, each stage's score (with the stage place in
 * small type), total and the two tiebreaks.
 */
export function MarathonStandingsTable({ standings }: { standings: MarathonStandings }) {
  const { t } = useTranslation();
  const stages = standings.stages;
  return (
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead className="w-12 text-right">{t("marathons.standings.place")}</TableHead>
          <TableHead>{t("marathons.standings.name")}</TableHead>
          {stages.map((stage, i) => (
            <TableHead
              key={stage.tournament}
              className="text-center"
              title={stage.name}
              aria-label={stage.name}
            >
              {t("marathons.standings.stageShort", { number: i + 1 })}
            </TableHead>
          ))}
          <TableHead className="text-right">{t("marathons.standings.total")}</TableHead>
          <TableHead className="text-right" title={t("marathons.standings.bestHelp")}>
            {t("marathons.standings.best")}
          </TableHead>
          <TableHead className="text-right" title={t("marathons.standings.placeSumHelp")}>
            {t("marathons.standings.placeSum")}
          </TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {standings.rows.map((row) => (
          <TableRow key={row.player}>
            <TableCell className="text-right tabular-nums">
              {formatPlace(row.place, row.placeTo)}
            </TableCell>
            <TableCell className="font-medium">{displayName(row)}</TableCell>
            {row.stages.map((result, i) => {
              const stage = stages[i];
              return (
                <TableCell
                  key={stage?.tournament ?? i}
                  className="text-center tabular-nums"
                  title={
                    result
                      ? t("marathons.standings.cellTitle", {
                          stage: stage?.name ?? "",
                          points: formatPoints(result.points),
                          place: stagePlace(result),
                        })
                      : undefined
                  }
                >
                  {result ? (
                    <span className="inline-flex flex-col leading-tight">
                      <span>{stageScore(result)}</span>
                      <span className="text-muted-foreground text-xs">{stagePlace(result)}</span>
                    </span>
                  ) : (
                    <span className="text-muted-foreground">–</span>
                  )}
                </TableCell>
              );
            })}
            <TableCell className="text-right font-semibold tabular-nums">
              {formatPoints(row.total)}
            </TableCell>
            <TableCell className="text-right tabular-nums">{formatPoints(row.best)}</TableCell>
            <TableCell className="text-right tabular-nums">{row.placeSum}</TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
