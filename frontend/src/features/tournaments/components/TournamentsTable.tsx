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
import type { TournamentSummary_Serialize as TournamentSummary } from "@/lib/bindings";
import { formatDateRange } from "../lib";
import { StatusBadge } from "./StatusBadge";

type Props = { tournaments: TournamentSummary[]; locale: string };

/** The tournament list, in the order given (newest first). */
export function TournamentsTable({ tournaments, locale }: Props) {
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
        {tournaments.map((tournament) => (
          <TableRow key={tournament.id}>
            <TableCell className="font-medium">
              <Link to={`/tournaments/${tournament.id}`} className="hover:underline">
                {tournament.name}
              </Link>
            </TableCell>
            <TableCell>
              {formatDateRange(tournament.startDate, tournament.endDate, locale)}
            </TableCell>
            <TableCell>{tournament.place}</TableCell>
            <TableCell className="text-right tabular-nums">{tournament.playerCount}</TableCell>
            <TableCell>
              <StatusBadge status={tournament.status} />
            </TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
