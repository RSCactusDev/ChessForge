import { ArrowDown, ArrowLeftRight, ArrowUp, PencilLine } from "lucide-react";
import { useRef } from "react";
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
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import type {
  BoardState_Serialize as BoardState,
  GameKind,
  GameResult,
  RoundDetails_Serialize as RoundDetails,
  TournamentPlayer_Serialize as TournamentPlayer,
  TournamentPlayerId,
} from "@/lib/bindings";
import { displayName } from "@/lib/names";
import { formatPoints } from "@/lib/score";
import { NOTATION, RESULTS, resultForKey } from "../results";

type Props = {
  details: RoundDetails;
  players: ReadonlyMap<TournamentPlayerId, TournamentPlayer>;
  busy: boolean;
  onMove: (from: number, to: number) => void;
  onSwap: (board: BoardState) => void;
  onResult: (board: number, result: GameResult | null) => void;
  onCorrect: (board: BoardState) => void;
  /** Chess + checkers: switches one board's game (absent in single-game tournaments). */
  onGameKind?: (board: number, kind: GameKind) => void;
};

/** The games of a round: rearranged while pending, results while published. */
export function RoundBoards({ details, players, busy, ...actions }: Props) {
  const { t } = useTranslation();
  const body = useRef<HTMLTableSectionElement>(null);
  const status = details.status;
  const scores = new Map(details.scoresBefore.map((s) => [s.player, s.points]));
  const last = details.boards.length;

  const name = (id: TournamentPlayerId) => {
    const p = players.get(id);
    return p ? displayName(p) : "";
  };
  const number = (id: TournamentPlayerId) => players.get(id)?.startNumber ?? "";
  const points = (id: TournamentPlayerId) => {
    const score = scores.get(id);
    return score === undefined ? "" : formatPoints(score);
  };
  const editable = (b: BoardState) => !b.setByWithdrawal && !b.notPlayed;

  /** Moves keyboard focus to the next board that takes a result. */
  const focusNext = (board: number) => {
    const rows = body.current?.querySelectorAll<HTMLElement>("tr[data-editable]") ?? [];
    for (const row of rows) {
      if (Number(row.dataset.board) > board) {
        row.focus();
        return;
      }
    }
  };

  const resultCell = (b: BoardState) => {
    if (b.notPlayed)
      return <span className="text-muted-foreground">{t("rounds.published.notPlayed")}</span>;
    if (status === "published" && editable(b)) {
      return (
        <ToggleGroup
          type="single"
          variant="outline"
          size="sm"
          aria-label={t("rounds.published.resultFor", { board: b.board })}
          value={b.result ?? ""}
          disabled={busy}
          onValueChange={(value) => actions.onResult(b.board, (value || null) as GameResult | null)}
        >
          {RESULTS.map((r) => (
            <ToggleGroupItem
              key={r}
              value={r}
              // The chosen result in green, so it's clear at a glance which one is entered.
              className="px-2 tabular-nums data-[state=on]:border-success data-[state=on]:bg-success data-[state=on]:font-semibold data-[state=on]:text-success-foreground data-[state=on]:hover:bg-success/90 data-[state=on]:hover:text-success-foreground"
              aria-label={t(`rounds.result.${r}`)}
              title={t(`rounds.result.${r}`)}
            >
              {NOTATION[r]}
            </ToggleGroupItem>
          ))}
        </ToggleGroup>
      );
    }
    return (
      <span className="grid">
        <span className="font-medium tabular-nums">{b.result ? NOTATION[b.result] : "–"}</span>
        {b.original && (
          <span className="text-muted-foreground text-xs">
            {t("rounds.closed.was", { result: NOTATION[b.original] })}
          </span>
        )}
        {b.setByWithdrawal && (
          <span className="text-muted-foreground text-xs">
            {t("rounds.published.setByWithdrawal")}
          </span>
        )}
      </span>
    );
  };

  return (
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead className="w-14 text-right">{t("rounds.columns.board")}</TableHead>
          {actions.onGameKind && <TableHead className="w-24">{t("rounds.columns.game")}</TableHead>}
          <TableHead>{t("rounds.columns.white")}</TableHead>
          <TableHead className="text-right">{t("rounds.columns.points")}</TableHead>
          <TableHead className="text-center">{t("rounds.columns.result")}</TableHead>
          <TableHead className="text-right">{t("rounds.columns.points")}</TableHead>
          <TableHead>{t("rounds.columns.black")}</TableHead>
          {status !== "published" && (
            <TableHead>
              <span className="sr-only">{t("rounds.columns.actions")}</span>
            </TableHead>
          )}
        </TableRow>
      </TableHeader>
      <TableBody ref={body}>
        {details.boards.map((b) => {
          const keyboard = status === "published" && editable(b);
          return (
            <TableRow
              key={b.board}
              data-board={b.board}
              data-editable={keyboard ? "" : undefined}
              tabIndex={keyboard ? 0 : undefined}
              className="focus-visible:bg-accent focus-visible:outline-none"
              onKeyDown={
                keyboard
                  ? (e) => {
                      if (e.altKey || e.ctrlKey || e.metaKey || busy) return;
                      const result = resultForKey(e.key);
                      if (result === undefined) return;
                      e.preventDefault();
                      actions.onResult(b.board, result);
                      if (result !== null) focusNext(b.board);
                    }
                  : undefined
              }
            >
              <TableCell className="text-right tabular-nums">{b.board}</TableCell>
              {actions.onGameKind && (
                <TableCell>
                  {status === "closed" ? (
                    <span className="text-sm">{t(`tournaments.game.${b.kind}`)}</span>
                  ) : (
                    <Button
                      variant="outline"
                      size="sm"
                      className={b.kind === "checkers" ? "h-7 border-success text-success" : "h-7"}
                      disabled={busy}
                      title={t("rounds.game.switchBoard", { board: b.board })}
                      aria-label={t("rounds.game.switchBoard", { board: b.board })}
                      onClick={() =>
                        actions.onGameKind?.(b.board, b.kind === "chess" ? "checkers" : "chess")
                      }
                    >
                      {t(`tournaments.game.${b.kind}`)}
                    </Button>
                  )}
                </TableCell>
              )}
              <TableCell>
                <span className="mr-2 text-muted-foreground tabular-nums">{number(b.white)}</span>
                {name(b.white)}
              </TableCell>
              <TableCell className="text-right tabular-nums">{points(b.white)}</TableCell>
              <TableCell className="text-center">{resultCell(b)}</TableCell>
              <TableCell className="text-right tabular-nums">{points(b.black)}</TableCell>
              <TableCell>
                <span className="mr-2 text-muted-foreground tabular-nums">{number(b.black)}</span>
                {name(b.black)}
              </TableCell>
              {status === "pending" && (
                <TableCell className="text-right">
                  <div className="flex justify-end gap-1">
                    <Button
                      variant="ghost"
                      size="icon"
                      className="size-7"
                      disabled={busy || b.board === 1}
                      aria-label={t("rounds.pending.moveUp", { board: b.board })}
                      onClick={() => actions.onMove(b.board, b.board - 1)}
                    >
                      <ArrowUp />
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon"
                      className="size-7"
                      disabled={busy || b.board === last}
                      aria-label={t("rounds.pending.moveDown", { board: b.board })}
                      onClick={() => actions.onMove(b.board, b.board + 1)}
                    >
                      <ArrowDown />
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon"
                      className="size-7"
                      disabled={busy}
                      aria-label={t("rounds.pending.swap", { board: b.board })}
                      onClick={() => actions.onSwap(b)}
                    >
                      <ArrowLeftRight />
                    </Button>
                  </div>
                </TableCell>
              )}
              {status === "closed" && (
                <TableCell className="text-right">
                  {!b.notPlayed && b.result && (
                    <Button
                      variant="ghost"
                      size="sm"
                      aria-label={t("rounds.closed.correct", { board: b.board })}
                      onClick={() => actions.onCorrect(b)}
                    >
                      <PencilLine />
                    </Button>
                  )}
                </TableCell>
              )}
            </TableRow>
          );
        })}
      </TableBody>
    </Table>
  );
}
