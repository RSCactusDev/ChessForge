import { cn } from "cn";
import { ChevronLeft, ChevronRight, Grid3x3, Lock, Megaphone, Trophy } from "lucide-react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { Link, useParams } from "react-router";
import { BackLink } from "@/components/BackLink";
import { Button } from "@/components/ui/button";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { useLanguage } from "@/features/settings/queries";
import { ConfirmDialog } from "@/features/tournaments/components/ConfirmDialog";
import { CorrectionDialog } from "@/features/tournaments/components/CorrectionDialog";
import { RoundGroupTabs } from "@/features/tournaments/components/GroupTabs";
import { PairRoundButton } from "@/features/tournaments/components/PairRoundButton";
import { RoundBoards } from "@/features/tournaments/components/RoundBoards";
import { RoundStartPosition } from "@/features/tournaments/components/RoundStartPosition";
import { PrintButton } from "@/features/tournaments/print/PrintDialog";
import {
  useCloseRound,
  useMoveBoard,
  usePublishRound,
  useRound,
  useSetGameKind,
  useSetResult,
  useSetRoundGameKind,
  useSwapColors,
  useTournament,
} from "@/features/tournaments/queries";
import { NOTATION } from "@/features/tournaments/results";
import type {
  BoardState_Serialize as BoardState,
  RoundDetails_Serialize as RoundDetails,
  TournamentDetails_Serialize as Tournament,
} from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { INTL_LOCALE } from "@/lib/language";
import { displayName } from "@/lib/names";
import { formatPoints } from "@/lib/score";

export function RoundPage() {
  const { t } = useTranslation();
  const params = useParams();
  const id = Number(params.id);
  const number = Number(params.number);
  const tournament = useTournament(id);
  const round = useRound(id, number);
  const error = tournament.error ?? round.error;

  return (
    <section className="grid gap-5">
      <BackLink to={`/tournaments/${id}`}>
        {tournament.data?.settings.name ?? t("rounds.back")}
      </BackLink>
      <RoundGroupTabs id={id} round={number} />
      {(tournament.isPending || round.isPending) && !error && (
        <p className="text-muted-foreground">{t("app.loading")}</p>
      )}
      {error && (
        <p role="alert" className="text-destructive">
          {errorMessage(t, error)}
        </p>
      )}
      {tournament.data && round.data && (
        // Keyed by tournament and round, so dialogs and errors don't carry over
        // between rounds, or between groups.
        <RoundView key={`${id}-${number}`} tournament={tournament.data} details={round.data} />
      )}
    </section>
  );
}

function RoundView({ tournament, details }: { tournament: Tournament; details: RoundDetails }) {
  const { t } = useTranslation();
  const { data: language = "lt" } = useLanguage();
  const locale = INTL_LOCALE[language];
  const { number, status } = details;
  const move = useMoveBoard(tournament.id, number);
  const swap = useSwapColors(tournament.id, number);
  const publish = usePublishRound(tournament.id, number);
  const setResult = useSetResult(tournament.id, number);
  const close = useCloseRound(tournament.id, number);
  const setGameKind = useSetGameKind(tournament.id, number);
  const setRoundGameKind = useSetRoundGameKind(tournament.id, number);
  const mixed = tournament.settings.mixedGames;
  const kinds = new Set(details.boards.map((b) => b.kind));
  const roundGame = kinds.size === 1 ? [...kinds][0] : "";
  // Once this round is closed, the next one can be paired from here.
  const pairNext = status === "closed" && tournament.nextRound === number + 1;
  const lastClosed = tournament.rounds.filter((r) => r.status === "closed").at(-1)?.number;
  const standingsLink = (view: "table" | "crosstable") => {
    const search = new URLSearchParams();
    if (view === "crosstable") search.set("view", view);
    if (number !== lastClosed) search.set("round", String(number));
    const query = search.toString();
    return `/tournaments/${tournament.id}/standings${query ? `?${query}` : ""}`;
  };
  const lastRound =
    status === "closed" && tournament.status === "finished" && number === tournament.roundCount;
  const [dialog, setDialog] = useState<"publish" | "close" | null>(null);
  const [toSwap, setToSwap] = useState<BoardState | null>(null);
  const [toCorrect, setToCorrect] = useState<BoardState | null>(null);

  const players = useMemo(
    () => new Map(tournament.players.map((p) => [p.id, p])),
    [tournament.players],
  );
  const name = (id: number) => {
    const p = players.get(id);
    return p ? displayName(p) : "";
  };
  const busy =
    move.isPending ||
    swap.isPending ||
    setResult.isPending ||
    setGameKind.isPending ||
    setRoundGameKind.isPending;
  const failed = [move, swap, setResult, setGameKind, setRoundGameKind].find(
    (m) => m.isError,
  )?.error;
  const paired = tournament.rounds.length;
  const atTime = new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "short" });

  return (
    <>
      <header className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-3">
          <h1 className="font-semibold text-2xl">{t("rounds.round", { number })}</h1>
          <span
            className={cn(
              "rounded-full border px-2 py-0.5 text-xs",
              status === "closed"
                ? "border-success bg-success text-success-foreground"
                : "text-muted-foreground",
            )}
          >
            {t(`rounds.status.${status}`)}
          </span>
        </div>
        <nav className="flex flex-wrap items-center gap-1">
          <PrintButton
            tournament={tournament.id}
            kinds={["pairings", "slips"]}
            defaults={{
              round: number,
              results: status === "closed",
              ratingChange: false,
              localRating: false,
              byStartNumber: false,
            }}
          />
          <Button variant="ghost" size="sm" asChild>
            {number > 1 ? (
              <Link to={`/tournaments/${tournament.id}/rounds/${number - 1}`}>
                <ChevronLeft />
                {t("rounds.previous")}
              </Link>
            ) : (
              <span aria-disabled className="opacity-50">
                <ChevronLeft />
                {t("rounds.previous")}
              </span>
            )}
          </Button>
          <Button variant="ghost" size="sm" asChild>
            {number < paired ? (
              <Link to={`/tournaments/${tournament.id}/rounds/${number + 1}`}>
                {t("rounds.next")}
                <ChevronRight />
              </Link>
            ) : (
              <span aria-disabled className="opacity-50">
                {t("rounds.next")}
                <ChevronRight />
              </span>
            )}
          </Button>
        </nav>
      </header>

      {status === "pending" && (
        <p className="text-muted-foreground text-sm">{t("rounds.pending.hint")}</p>
      )}
      {status === "published" && (
        <p className="text-muted-foreground text-sm">{t("rounds.published.shortcuts")}</p>
      )}

      {mixed && status !== "closed" && (
        <div className="flex flex-wrap items-center gap-3">
          <span id="round-game-label" className="font-medium text-sm">
            {t("rounds.game.round")}
          </span>
          <ToggleGroup
            type="single"
            variant="outline"
            aria-labelledby="round-game-label"
            value={roundGame}
            disabled={busy}
            onValueChange={(value) => {
              if (value === "chess" || value === "checkers") setRoundGameKind.mutate(value);
            }}
          >
            {(["chess", "checkers"] as const).map((g) => (
              <ToggleGroupItem
                key={g}
                value={g}
                className="px-4 data-[state=on]:border-success data-[state=on]:bg-success data-[state=on]:font-semibold data-[state=on]:text-success-foreground data-[state=on]:hover:bg-success/90 data-[state=on]:hover:text-success-foreground"
              >
                {t(`tournaments.game.${g}`)}
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
          <span className="text-muted-foreground text-sm">{t("rounds.game.hint")}</span>
        </div>
      )}
      {details.startPosition && (
        <RoundStartPosition
          tournament={tournament.id}
          round={number}
          position={details.startPosition}
          editable={details.startPositionEditable}
        />
      )}
      <RoundBoards
        details={details}
        players={players}
        busy={busy}
        onMove={(from, to) => move.mutate({ from, to })}
        onSwap={(board) => {
          swap.reset();
          setToSwap(board);
        }}
        onResult={(board, result) => setResult.mutate({ board, result })}
        onCorrect={setToCorrect}
        onGameKind={mixed ? (board, kind) => setGameKind.mutate({ board, kind }) : undefined}
      />
      {failed != null && (
        <p role="alert" className="text-destructive text-sm">
          {errorMessage(t, failed)}
        </p>
      )}

      {details.bye !== null && (
        <p className="text-sm">
          {t("rounds.bye", { name: name(details.bye), points: formatPoints(details.byePoints) })}
        </p>
      )}
      {details.absences.map((a) => (
        <p key={a.player} className="text-sm">
          {t(`rounds.${a.kind}`, { name: name(a.player) })}
        </p>
      ))}

      {status === "pending" && (
        <Button className="w-fit" onClick={() => setDialog("publish")}>
          <Megaphone />
          {t("rounds.pending.publish")}
        </Button>
      )}
      {status === "published" && (
        <div className="flex flex-wrap items-center gap-3">
          <Button
            className="w-fit"
            disabled={details.missingResults > 0}
            onClick={() => {
              close.reset();
              setDialog("close");
            }}
          >
            <Lock />
            {t("rounds.published.close")}
          </Button>
          <span className="text-muted-foreground text-sm" aria-live="polite">
            {details.missingResults > 0
              ? t("rounds.published.missing", { count: details.missingResults })
              : t("rounds.published.complete")}
          </span>
        </div>
      )}

      {pairNext && <PairRoundButton tournament={tournament} round={number + 1} />}
      {lastRound && <p className="text-muted-foreground text-sm">{t("rounds.finished")}</p>}
      {status === "closed" && (
        // Standings and crosstable after this round (the latest one opens on "latest").
        <div className="flex flex-wrap gap-2">
          <Button variant="outline" asChild>
            <Link to={standingsLink("table")}>
              <Trophy />
              {t("standings.view.table")}
            </Link>
          </Button>
          <Button variant="outline" asChild>
            <Link to={standingsLink("crosstable")}>
              <Grid3x3 />
              {t("standings.view.crosstable")}
            </Link>
          </Button>
        </div>
      )}

      {details.corrections.length > 0 && (
        <section className="grid gap-2" aria-labelledby="corrections-title">
          <h2 id="corrections-title" className="font-semibold">
            {t("rounds.closed.corrections")}
          </h2>
          <ul className="grid gap-1 text-sm">
            {details.corrections.map((c) => (
              <li key={`${c.at}-${c.board}`}>
                <span className="mr-2 text-muted-foreground">{atTime.format(new Date(c.at))}</span>
                {t("rounds.closed.correctionLine", {
                  board: c.board,
                  previous: NOTATION[c.previous],
                  corrected: NOTATION[c.corrected],
                  reason: c.reason,
                })}
              </li>
            ))}
          </ul>
        </section>
      )}

      <ConfirmDialog
        open={toSwap !== null}
        onOpenChange={(open) => !open && setToSwap(null)}
        title={t("rounds.pending.swapTitle")}
        description={
          toSwap
            ? t("rounds.pending.swapDescription", {
                white: name(toSwap.white),
                black: name(toSwap.black),
              })
            : ""
        }
        confirm={t("rounds.pending.swapConfirm")}
        pending={swap.isPending}
        error={swap.error}
        onConfirm={() => toSwap && swap.mutate(toSwap.board, { onSuccess: () => setToSwap(null) })}
      />
      <ConfirmDialog
        open={dialog === "publish"}
        onOpenChange={(open) => {
          if (open) publish.reset();
          if (!open) setDialog(null);
        }}
        title={t("rounds.pending.publishTitle", { number })}
        description={t("rounds.pending.publishDescription")}
        confirm={t("rounds.pending.publishConfirm")}
        pending={publish.isPending}
        error={publish.error}
        onConfirm={() => publish.mutate(undefined, { onSuccess: () => setDialog(null) })}
      />
      <ConfirmDialog
        open={dialog === "close"}
        onOpenChange={(open) => !open && setDialog(null)}
        title={t("rounds.published.closeTitle", { number })}
        description={t("rounds.published.closeDescription")}
        confirm={t("rounds.published.closeConfirm")}
        pending={close.isPending}
        error={close.error}
        onConfirm={() => close.mutate(undefined, { onSuccess: () => setDialog(null) })}
      />
      <CorrectionDialog
        tournament={tournament.id}
        round={number}
        board={toCorrect}
        onClose={() => setToCorrect(null)}
      />
    </>
  );
}
