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
import type { TournamentRow } from "../groups";
import { formatDateRange } from "../lib";
import { StatusBadge } from "./StatusBadge";

type Props = { rows: TournamentRow[]; locale: string };

/** The tournament list, in the order given (newest first); groups fold into one row. */
export function TournamentsTable({ rows, locale }: Props) {
  const { t } = useTranslation();
  return (
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead>{t("tournaments.columns.name")}</TableHead>
          <TableHead>{t("tournaments.columns.dates")}</TableHead>
          <TableHead>{t("tournaments.columns.place")}</TableHead>
          <TableHead className="text-right">{t("tournaments.columns.players")}</TableHead>
          <TableHead>{t("tournaments.columns.status")}</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {rows.map((row) =>
          row.kind === "tournament" ? (
            <TableRow key={`t${row.tournament.id}`}>
              <TableCell className="font-medium">
                <Link to={`/tournaments/${row.tournament.id}`} className="hover:underline">
                  {row.tournament.name}
                </Link>
              </TableCell>
              <TableCell>
                {formatDateRange(row.tournament.startDate, row.tournament.endDate, locale)}
              </TableCell>
              <TableCell>{row.tournament.place}</TableCell>
              <TableCell className="text-right tabular-nums">
                {row.tournament.playerCount}
              </TableCell>
              <TableCell>
                <StatusBadge status={row.tournament.status} />
              </TableCell>
            </TableRow>
          ) : (
            <TableRow key={`e${row.event.id}`}>
              <TableCell className="font-medium">
                <Link to={`/tournaments/${row.groups[0]?.id ?? ""}`} className="hover:underline">
                  {row.event.name}
                </Link>
                <div className="font-normal text-muted-foreground text-xs">
                  {t("groups.count", { count: row.event.groups.length })}:{" "}
                  {row.event.groups.map((g) => g.name).join(" · ")}
                </div>
              </TableCell>
              <TableCell>{formatDateRange(row.startDate, row.endDate, locale)}</TableCell>
              <TableCell>{row.place}</TableCell>
              <TableCell className="text-right tabular-nums">{row.playerCount}</TableCell>
              <TableCell>
                <StatusBadge status={row.status} />
              </TableCell>
            </TableRow>
          ),
        )}
      </TableBody>
    </Table>
  );
}
