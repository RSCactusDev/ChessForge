import { Layers, Play, Plus, RefreshCw, Settings, Trash2, Undo2 } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useNavigate, useParams } from "react-router";
import { BackLink } from "@/components/BackLink";
import { SyncNamesDialog } from "@/components/SyncNamesDialog";
import { Button } from "@/components/ui/button";
import { localRatingShown } from "@/features/local-ratings/lib";
import { useLocalRatingsBefore } from "@/features/local-ratings/queries";
import { PlayerFormDialog } from "@/features/players/components/PlayerFormDialog";
import { usePlayers } from "@/features/players/queries";
import { useLanguage } from "@/features/settings/queries";
import { AddPlayersDialog } from "@/features/tournaments/components/AddPlayersDialog";
import { ConfirmDialog } from "@/features/tournaments/components/ConfirmDialog";
import { EntriesTable } from "@/features/tournaments/components/EntriesTable";
import { EventGroupsDialog } from "@/features/tournaments/components/EventGroupsDialog";
import { ExportTrfButton } from "@/features/tournaments/components/ExportTrfButton";
import { GroupTabs } from "@/features/tournaments/components/GroupTabs";
import { RoundsStrip } from "@/features/tournaments/components/RoundsStrip";
import { SeedingSection } from "@/features/tournaments/components/SeedingSection";
import { SplitIntoGroupsDialog } from "@/features/tournaments/components/SplitIntoGroupsDialog";
import { StatusBadge } from "@/features/tournaments/components/StatusBadge";
import { TournamentSettingsDialog } from "@/features/tournaments/components/TournamentSettingsDialog";
import { TournamentStartPosition } from "@/features/tournaments/components/TournamentStartPosition";
import { WithdrawDialog } from "@/features/tournaments/components/WithdrawDialog";
import { checkersRatingsOf, formatDateRange } from "@/features/tournaments/lib";
import { PrintButton } from "@/features/tournaments/print/PrintDialog";
import {
  useDeleteTournament,
  useRemovePlayer,
  useStartTournament,
  useTournament,
  useTournamentEvent,
  useUndoStartTournament,
} from "@/features/tournaments/queries";
import type {
  TournamentDetails_Serialize as Tournament,
  TournamentPlayer_Serialize as TournamentPlayer,
} from "@/lib/bindings";
import { useEntryNameDifferences } from "@/lib/entryNames";
import { errorMessage } from "@/lib/errors";
import { INTL_LOCALE } from "@/lib/language";
import { isFideRated } from "@/lib/timeControl";

export function TournamentPage() {
  const { t } = useTranslation();
  const id = Number(useParams().id);
  const tournament = useTournament(id);

  return (
    <section className="grid gap-6">
      <BackLink to="/tournaments">{t("tournaments.page.back")}</BackLink>
      {tournament.isPending && <p className="text-muted-foreground">{t("app.loading")}</p>}
      {tournament.isError && (
        <p role="alert" className="text-destructive">
          {errorMessage(t, tournament.error)}
        </p>
      )}
      {tournament.data && <TournamentDetails tournament={tournament.data} />}
    </section>
  );
}

function TournamentDetails({ tournament }: { tournament: Tournament }) {
  const { t } = useTranslation();
  const { data: language = "lt" } = useLanguage();
  const locale = INTL_LOCALE[language];
  const navigate = useNavigate();
  const players = usePlayers();
  const remove = useRemovePlayer(tournament.id);
  const start = useStartTournament(tournament.id);
  const undoStart = useUndoStartTournament(tournament.id);
  // The start can be undone until a round is closed.
  const canUndoStart =
    tournament.status === "started" && !tournament.rounds.some((r) => r.status === "closed");
  const resultsEntered = tournament.rounds
    .flatMap((r) => r.games)
    .filter((g) => g.result !== null && g.result !== undefined).length;
  const del = useDeleteTournament();
  const [syncOpen, setSyncOpen] = useState(false);
  // The player being edited from this tournament (in the shared player list).
  const [editingPlayer, setEditingPlayer] = useState<number | null>(null);
  // A new player created from the Add players dialog, and the one just made.
  const [creatingPlayer, setCreatingPlayer] = useState(false);
  const [createdPlayer, setCreatedPlayer] = useState<number | null>(null);
  const editedPlayer = players.data?.find((p) => p.id === editingPlayer) ?? null;
  const [groupsOpen, setGroupsOpen] = useState(false);
  const event = useTournamentEvent(tournament.id).data ?? null;
  // Chess tournaments: the local rating before it, beside the FIDE one (on request).
  const showLocalToggle = tournament.settings.timeControl !== "checkers";
  const [showLocalBefore, setShowLocalBefore] = useState(false);
  const localBefore = useLocalRatingsBefore(tournament.id, showLocalToggle && showLocalBefore);
  // Drafts follow the player list from now on; older differences show here too.
  const names = useEntryNameDifferences(null, tournament.id);
  const nameDiffs = names.data ?? [];
  const [dialog, setDialog] = useState<
    "settings" | "add" | "start" | "undoStart" | "delete" | "deleteStarted" | null
  >(null);
  const [withdrawing, setWithdrawing] = useState<TournamentPlayer | null>(null);
  const close = (open: boolean) => !open && setDialog(null);

  const { settings } = tournament;
  const draft = tournament.status === "draft";
  const roundsWarning = tournament.tooManySwissRounds
    ? t("tournaments.swissRoundsWarning", {
        players: tournament.players.length,
        count: tournament.recommendedMaxRounds,
      })
    : undefined;
  const seeded = tournament.seeding !== null;
  const details = [
    formatDateRange(settings.startDate, settings.endDate, locale),
    settings.place,
    t(`tournaments.pairingSystem.${settings.pairingSystem}`),
    settings.chess960 && t("tournaments.game.chess960"),
    settings.timeControlText ?? t(`tournaments.timeControl.${settings.timeControl}`),
  ].filter(Boolean);

  return (
    <>
      <header className="flex flex-wrap items-start justify-between gap-3">
        <div className="grid gap-1">
          <div className="flex items-center gap-3">
            <h1 className="font-semibold text-2xl">{event ? event.name : settings.name}</h1>
            <StatusBadge status={tournament.status} />
          </div>
          <p className="text-muted-foreground text-sm">{details.join(" · ")}</p>
        </div>
        <div className="flex flex-wrap items-start gap-2">
          <Button variant="outline" onClick={() => setGroupsOpen(true)}>
            <Layers />
            {t("groups.edit.button")}
          </Button>
          {!draft && (
            <PrintButton
              asReport
              tournament={tournament.id}
              kinds={["report", "playerList", "standings", "crosstable", "colors"]}
              defaults={{
                round: null,
                results: false,
                ratingChange: false,
                localRating: false,
                byStartNumber: false,
              }}
              localAvailable={localRatingShown({
                finished: tournament.status === "finished",
                ratedLocally: settings.ratedLocally,
                afterRound: null,
                roundCount: tournament.roundCount,
              })}
            />
          )}
          {!draft && isFideRated(settings) && (
            <ExportTrfButton id={tournament.id} name={settings.name} />
          )}
          {nameDiffs.length > 0 && (
            <Button variant="outline" onClick={() => setSyncOpen(true)}>
              <RefreshCw />
              {t("syncNames.button", { count: nameDiffs.length })}
            </Button>
          )}
          <Button variant="outline" onClick={() => setDialog("settings")}>
            <Settings />
            {t("tournaments.page.settings")}
          </Button>
          <Button
            variant="outline"
            onClick={() => {
              del.reset();
              setDialog("delete");
            }}
          >
            <Trash2 />
            {t("tournaments.page.delete")}
          </Button>
        </div>
      </header>
      {event && (
        <GroupTabs event={event} current={tournament.id} to={(id) => `/tournaments/${id}`} />
      )}

      {settings.chess960 && settings.chess960.samePosition !== null && (
        <TournamentStartPosition
          key={tournament.id}
          tournament={tournament.id}
          number={settings.chess960.samePosition}
        />
      )}

      {draft && roundsWarning && (
        <p
          role="status"
          className="rounded-md border border-warning px-3 py-2 text-sm text-warning"
        >
          {roundsWarning}
        </p>
      )}

      <section className="grid gap-3" aria-labelledby="entries-title">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <h2 id="entries-title" className="font-semibold text-lg">
            {t("tournaments.entries.title")}{" "}
            <span className="font-normal text-muted-foreground text-sm">
              {t("tournaments.playerCount", { count: tournament.players.length })}
            </span>
          </h2>
          {showLocalToggle && (
            <label className="ml-auto flex cursor-pointer items-center gap-2 text-sm">
              <input
                type="checkbox"
                className="size-4 accent-primary"
                checked={showLocalBefore}
                onChange={(e) => setShowLocalBefore(e.target.checked)}
              />
              {t("tournaments.showLocalBefore")}
            </label>
          )}
          {draft && (
            <Button variant="outline" onClick={() => setDialog("add")}>
              <Plus />
              {t("tournaments.entries.add")}
            </Button>
          )}
        </div>
        {!draft && (
          <p className="text-muted-foreground text-sm">{t("tournaments.entries.locked")}</p>
        )}
        {remove.isError && (
          <p role="alert" className="text-destructive text-sm">
            {errorMessage(t, remove.error)}
          </p>
        )}
        {tournament.players.length === 0 ? (
          <p className="text-muted-foreground">{t("tournaments.entries.empty")}</p>
        ) : (
          <EntriesTable
            players={tournament.players}
            timeControl={settings.timeControl}
            onRemove={draft ? (player) => remove.mutate(player) : undefined}
            removing={remove.isPending}
            withdrawals={draft ? undefined : tournament.withdrawals}
            onWithdraw={tournament.status === "started" ? setWithdrawing : undefined}
            onEdit={(p) => setEditingPlayer(p.playerId)}
            canEdit={(p) => players.data?.some((pl) => pl.id === p.playerId) ?? false}
            checkersRatings={checkersRatingsOf(tournament)}
            localBefore={showLocalBefore ? localBefore.data : undefined}
          />
        )}
      </section>

      {!draft && <RoundsStrip tournament={tournament} />}

      {canUndoStart && (
        <div className="grid gap-1">
          <Button
            variant="outline"
            className="w-fit"
            onClick={() => {
              undoStart.reset();
              setDialog("undoStart");
            }}
          >
            <Undo2 />
            {t("tournaments.undoStart.button")}
          </Button>
          <p className="text-muted-foreground text-sm">{t("tournaments.undoStart.hint")}</p>
        </div>
      )}

      <SeedingSection tournament={tournament} />

      {draft && (
        <div className="grid gap-2 border-t pt-4">
          <Button
            className="w-fit"
            disabled={!seeded || tournament.players.length < 2}
            onClick={() => {
              start.reset();
              setDialog("start");
            }}
          >
            <Play />
            {t("tournaments.start.button")}
          </Button>
          {!seeded && tournament.players.length >= 2 && (
            <p className="text-muted-foreground text-sm">{t("tournaments.start.needsSeeding")}</p>
          )}
          {tournament.players.length < 2 && (
            <p className="text-muted-foreground text-sm">{t("errors.tooFewPlayers")}</p>
          )}
        </div>
      )}

      <WithdrawDialog
        tournament={tournament.id}
        swiss={tournament.settings.pairingSystem === "swissDutch"}
        player={withdrawing}
        onClose={() => setWithdrawing(null)}
      />
      {!event && (
        <SplitIntoGroupsDialog
          open={groupsOpen}
          onOpenChange={setGroupsOpen}
          tournament={tournament.id}
          name={settings.name}
        />
      )}
      {event && (
        <EventGroupsDialog
          open={groupsOpen}
          onOpenChange={setGroupsOpen}
          event={event}
          current={tournament.id}
        />
      )}
      <PlayerFormDialog
        open={creatingPlayer}
        player={null}
        onOpenChange={setCreatingPlayer}
        onSaved={(p) => setCreatedPlayer(p.id)}
      />
      <PlayerFormDialog
        open={editedPlayer !== null}
        player={editedPlayer}
        onOpenChange={(open) => {
          if (!open) setEditingPlayer(null);
        }}
      />
      <SyncNamesDialog
        open={syncOpen}
        onOpenChange={setSyncOpen}
        differences={nameDiffs}
        mode="tournament"
      />
      <TournamentSettingsDialog
        open={dialog === "settings"}
        tournament={tournament}
        event={event}
        onOpenChange={close}
      />
      {draft && (
        <AddPlayersDialog
          open={dialog === "add"}
          onOpenChange={close}
          tournament={tournament}
          players={players.data ?? []}
          onNewPlayer={() => setCreatingPlayer(true)}
          created={createdPlayer}
        />
      )}
      <ConfirmDialog
        open={dialog === "start"}
        onOpenChange={close}
        title={t("tournaments.start.dialogTitle")}
        description={t("tournaments.start.dialogDescription")}
        warning={roundsWarning}
        confirm={t("tournaments.start.confirm")}
        pending={start.isPending}
        error={start.error}
        onConfirm={() => start.mutate(undefined, { onSuccess: () => setDialog(null) })}
      />
      <ConfirmDialog
        open={dialog === "undoStart"}
        onOpenChange={close}
        title={t("tournaments.undoStart.dialogTitle")}
        description={t("tournaments.undoStart.dialogDescription")}
        warning={
          resultsEntered > 0
            ? t("tournaments.undoStart.resultsWarning", { count: resultsEntered })
            : undefined
        }
        confirm={t("tournaments.undoStart.confirm")}
        pending={undoStart.isPending}
        error={undoStart.error}
        onConfirm={() => undoStart.mutate(undefined, { onSuccess: () => setDialog(null) })}
      />
      <ConfirmDialog
        open={dialog === "delete"}
        onOpenChange={close}
        title={t("tournaments.deleteDialog.title")}
        description={
          draft
            ? t("tournaments.deleteDialog.description", { name: settings.name })
            : t("tournaments.deleteDialog.startedDescription", { name: settings.name })
        }
        confirm={t("tournaments.deleteDialog.confirm")}
        destructive
        pending={del.isPending}
        error={del.error}
        onConfirm={() =>
          draft
            ? del.mutate(
                { id: tournament.id, confirmedStarted: false },
                { onSuccess: () => navigate("/tournaments", { replace: true }) },
              )
            : // A started or finished tournament: ask a second time.
              setDialog("deleteStarted")
        }
      />
      <ConfirmDialog
        open={dialog === "deleteStarted"}
        onOpenChange={close}
        title={t("tournaments.deleteDialog.sureTitle")}
        description={t("tournaments.deleteDialog.sureDescription", {
          name: settings.name,
          count: tournament.rounds.length,
        })}
        confirm={t("tournaments.deleteDialog.yes")}
        cancel={t("tournaments.deleteDialog.no")}
        destructive
        pending={del.isPending}
        error={del.error}
        onConfirm={() =>
          del.mutate(
            { id: tournament.id, confirmedStarted: true },
            { onSuccess: () => navigate("/tournaments", { replace: true }) },
          )
        }
      />
    </>
  );
}
