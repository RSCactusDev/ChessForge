import {
  ArrowLeft,
  ChevronLeft,
  ChevronRight,
  Grid3x3,
  Lock,
  Megaphone,
  Swords,
  Trophy,
} from "lucide-react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { Link, useNavigate, useParams } from "react-router";
import { Button } from "@/components/ui/button";
import { useLanguage } from "@/features/settings/queries";
import { ConfirmDialog } from "@/features/tournaments/components/ConfirmDialog";
import { CorrectionDialog } from "@/features/tournaments/components/CorrectionDialog";
import { RoundBoards } from "@/features/tournaments/components/RoundBoards";
import { PrintButton } from "@/features/tournaments/print/PrintDialog";
import {
  useCloseRound,
  useMoveBoard,
  usePairNextRound,
  usePublishRound,
  useRound,
  useSetResult,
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
      <Link
        to={`/tournaments/${id}`}
        className="inline-flex w-fit items-center gap-1 text-muted-foreground text-sm hover:text-foreground"
      >
        <ArrowLeft className="size-4" aria-hidden />
        {tournament.data?.settings.name ?? t("rounds.back")}
      </Link>
      {(tournament.isPending || round.isPending) && !error && (
        <p className="text-muted-foreground">{t("app.loading")}</p>
      )}
      {error && (
        <p role="alert" className="text-destructive">
          {errorMessage(t, error)}
        </p>
      )}
      {tournament.data && round.data && (
        // Keyed by round, so dialogs and errors don't carry over between rounds.
        <RoundView key={number} tournament={tournament.data} details={round.data} />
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
  const pair = usePairNextRound(tournament.id);
  const navigate = useNavigate();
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
  const busy = move.isPending || swap.isPending || setResult.isPending;
  const failed = [move, swap, setResult].find((m) => m.isError)?.error;
  const paired = tournament.rounds.length;
  const atTime = new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "short" });

  return (
    <>
      <header className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-3">
          <h1 className="font-semibold text-2xl">{t("rounds.round", { number })}</h1>
          <span className="rounded-full border px-2 py-0.5 text-muted-foreground text-xs">
            {t(`rounds.status.${status}`)}
          </span>
        </div>
        <nav className="flex flex-wrap items-center gap-1">
          <PrintButton
            tournament={tournament.id}
            kinds={["pairings", "slips"]}
            defaults={{ round: number, results: status === "closed", ratingChange: false }}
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

      {pairNext && (
        <div className="grid gap-2">
          <Button
            className="w-fit"
            disabled={pair.isPending}
            onClick={() =>
              pair.mutate(undefined, {
                onSuccess: (saved) => navigate(`/tournaments/${saved.id}/rounds/${number + 1}`),
              })
            }
          >
            <Swords />
            {t("rounds.pair", { number: number + 1 })}
          </Button>
          {pair.isError && (
            <p role="alert" className="text-destructive text-sm">
              {errorMessage(t, pair.error)}
            </p>
          )}
        </div>
      )}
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
