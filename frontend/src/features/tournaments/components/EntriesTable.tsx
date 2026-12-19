import { LogOut, Pencil, X } from "lucide-react";
import { useTranslation } from "react-i18next";
import { PlayerName } from "@/components/PlayerName";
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
  TimeControl,
  TournamentPlayer_Serialize as TournamentPlayer,
  TournamentPlayerId,
  Withdrawal,
} from "@/lib/bindings";
import { displayName } from "@/lib/names";
import { orderedPlayers, ratingFor } from "../lib";

type Props = {
  players: TournamentPlayer[];
  timeControl: TimeControl;
  /** Shown only while players can be removed (Draft). */
  onRemove?: (id: TournamentPlayerId) => void;
  removing?: boolean;
  /** After the start: withdrawals so far, and the action to record one. */
  withdrawals?: Withdrawal[];
  onWithdraw?: (player: TournamentPlayer) => void;
  /** Edits the player in the player list (shown where `canEdit` allows: they still exist). */
  onEdit?: (player: TournamentPlayer) => void;
  canEdit?: (player: TournamentPlayer) => boolean;
  /** Chess + checkers: local checkers ratings, shown beside the chess rating. */
  checkersRatings?: ReadonlyMap<TournamentPlayerId, number>;
  /** Local ratings before the tournament, shown beside the FIDE rating when given. */
  localBefore?: ReadonlyMap<TournamentPlayerId, number>;
};

/** Entered players, by start number once assigned, otherwise by name. */
export function EntriesTable({
  players,
  timeControl,
  onRemove,
  removing = false,
  withdrawals,
  onWithdraw,
  onEdit,
  canEdit = () => true,
  checkersRatings,
  localBefore,
}: Props) {
  const { t } = useTranslation();
  const withdrawn = new Map(withdrawals?.map((w) => [w.player, w.treatment]));
  const actions = onRemove !== undefined || onWithdraw !== undefined || onEdit !== undefined;
  return (
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead className="w-12 text-right">
            {t("tournaments.entries.columns.startNumber")}
          </TableHead>
          <TableHead>{t("tournaments.entries.columns.name")}</TableHead>
          <TableHead className="text-right">
            {checkersRatings
              ? t("tournaments.ratingChess")
              : t("tournaments.entries.columns.rating")}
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
          <TableHead>{t("tournaments.entries.columns.city")}</TableHead>
          <TableHead>{t("tournaments.entries.columns.club")}</TableHead>
          {withdrawals && <TableHead>{t("tournaments.entries.columns.status")}</TableHead>}
          {actions && (
            <TableHead>
              <span className="sr-only">{t("tournaments.entries.columns.actions")}</span>
            </TableHead>
          )}
        </TableRow>
      </TableHeader>
      <TableBody>
        {orderedPlayers(players).map((p) => (
          <TableRow key={p.id}>
            <TableCell className="text-right tabular-nums">{p.startNumber}</TableCell>
            <TableCell className="font-medium">
              <PlayerName player={p} showTitle={timeControl !== "checkers"} />
            </TableCell>
            <TableCell className="text-right tabular-nums">{ratingFor(p, timeControl)}</TableCell>
            {checkersRatings && (
              <TableCell className="text-right tabular-nums">{checkersRatings.get(p.id)}</TableCell>
            )}
            {localBefore && (
              <TableCell className="text-right tabular-nums">{localBefore.get(p.id)}</TableCell>
            )}
            <TableCell>{p.city}</TableCell>
            <TableCell>{p.club}</TableCell>
            {withdrawals && (
              <TableCell className="text-muted-foreground text-sm">
                {withdrawn.get(p.id) === "annul" && t("rounds.withdraw.withdrawnAnnul")}
                {withdrawn.get(p.id) === "forfeitRemaining" &&
                  t("rounds.withdraw.withdrawnForfeit")}
              </TableCell>
            )}
            {actions && (
              <TableCell className="text-right">
                <div className="flex justify-end gap-1">
                  {onEdit && canEdit(p) && (
                    <Button
                      variant="ghost"
                      size="icon"
                      className="size-7"
                      aria-label={t("tournaments.entries.edit", { name: displayName(p) })}
                      title={t("tournaments.entries.edit", { name: displayName(p) })}
                      onClick={() => onEdit(p)}
                    >
                      <Pencil />
                    </Button>
                  )}
                  {onWithdraw && !withdrawn.has(p.id) && (
                    <Button
                      variant="ghost"
                      size="icon"
                      className="size-7"
                      aria-label={t("rounds.withdraw.action", { name: displayName(p) })}
                      title={t("rounds.withdraw.action", { name: displayName(p) })}
                      onClick={() => onWithdraw(p)}
                    >
                      <LogOut />
                    </Button>
                  )}
                  {onRemove && (
                    <Button
                      variant="ghost"
                      size="icon"
                      className="size-7"
                      disabled={removing}
                      aria-label={t("tournaments.entries.remove", { name: displayName(p) })}
                      onClick={() => onRemove(p.id)}
                    >
                      <X />
                    </Button>
                  )}
                </div>
              </TableCell>
            )}
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
