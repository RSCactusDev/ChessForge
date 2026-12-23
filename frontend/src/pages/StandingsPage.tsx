import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useParams, useSearchParams } from "react-router";
import { BackLink } from "@/components/BackLink";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { localRatingShown, localStandings } from "@/features/local-ratings/lib";
import { useLocalRatingReports, useLocalRatingsBefore } from "@/features/local-ratings/queries";
import { useLanguage, useShowMedals } from "@/features/settings/queries";
import { TournamentStatisticsView } from "@/features/statistics/components/TournamentStatisticsView";
import { useTournamentStatistics } from "@/features/statistics/queries";
import {
  type Category,
  isActive,
  neededDetails,
  parseCategory,
  writeCategory,
} from "@/features/tournaments/category";
import { CategoryFilterBar } from "@/features/tournaments/components/CategoryFilterBar";
import { ColorsTable } from "@/features/tournaments/components/ColorsTable";
import { CrosstableGrid } from "@/features/tournaments/components/CrosstableGrid";
import { TournamentGroupTabs } from "@/features/tournaments/components/GroupTabs";
import { CountedRounds, RoundPicker } from "@/features/tournaments/components/RoundPicker";
import { StandingsTable } from "@/features/tournaments/components/StandingsTable";
import { SwissCrosstable } from "@/features/tournaments/components/SwissCrosstable";
import { checkersRatingsOf } from "@/features/tournaments/lib";
import { PrintButton } from "@/features/tournaments/print/PrintDialog";
import {
  useCategoryStandings,
  useCrosstable,
  useRatingReports,
  useTournament,
} from "@/features/tournaments/queries";
import type {
  CategoryStandings_Serialize as CategoryStandings,
  Crosstable_Serialize as CrosstableData,
  TournamentDetails_Serialize as Tournament,
  TournamentPlayer_Serialize as TournamentPlayer,
  TournamentPlayerId,
} from "@/lib/bindings";
import { type CrosstableOrder, orderCrosstable } from "@/lib/crosstableOrder";
import { errorMessage } from "@/lib/errors";
import { INTL_LOCALE } from "@/lib/language";
import { displayName } from "@/lib/names";
import { isFideRated } from "@/lib/timeControl";

export function StandingsPage() {
  const { t } = useTranslation();
  const id = Number(useParams().id);
  const tournament = useTournament(id);
  const view = useSearchParams()[0].get("view");

  return (
    <section className="grid gap-5">
      <BackLink to={`/tournaments/${id}`}>
        {tournament.data?.settings.name ?? t("rounds.back")}
      </BackLink>
      <TournamentGroupTabs
        id={id}
        to={(other) => `/tournaments/${other}/standings${viewSearch(view)}`}
      />
      {tournament.isPending && <p className="text-muted-foreground">{t("app.loading")}</p>}
      {tournament.isError && (
        <p role="alert" className="text-destructive">
          {errorMessage(t, tournament.error)}
        </p>
      )}
      {tournament.data && <Standings tournament={tournament.data} />}
    </section>
  );
}

const VIEWS = ["table", "crosstable", "colors", "statistics"] as const;

/** The address part that keeps a view (the table needs none), e.g. in another group. */
function viewSearch(view: string | null): string {
  const known = VIEWS.find((v) => v === view);
  return known && known !== "table" ? `?view=${known}` : "";
}

function Standings({ tournament }: { tournament: Tournament }) {
  const { t } = useTranslation();
  const [search, setSearch] = useSearchParams();
  const view = VIEWS.find((v) => v === search.get("view")) ?? "table";
  /** The table and the crosstable show the standings after a chosen round. */
  const byRound = view === "table" || view === "crosstable";
  const { data: language = "lt" } = useLanguage();
  // `?round=n` opens the table after that closed round (e.g. from a round page); else the latest.
  const [afterRound, setAfterRound] = useState<number | null>(() => {
    const round = Number(search.get("round"));
    const closed = tournament.rounds.some((r) => r.number === round && r.status === "closed");
    return closed ? round : null;
  });
  const [showChange, setShowChange] = useState(false);
  const [showLocal, setShowLocal] = useState(false);
  const [showLocalBefore, setShowLocalBefore] = useState(false);
  const localBeforeShown = tournament.settings.timeControl !== "checkers";
  const localBefore = useLocalRatingsBefore(tournament.id, localBeforeShown && showLocalBefore);
  const [crossOrder, setCrossOrder] = useState<CrosstableOrder>("place");
  const { data: showMedals = false } = useShowMedals();
  const isFinal =
    tournament.status === "finished" &&
    (afterRound === null || afterRound === tournament.roundCount);
  const localAvailable = localRatingShown({
    finished: tournament.status === "finished",
    ratedLocally: tournament.settings.ratedLocally,
    afterRound,
    roundCount: tournament.roundCount,
  });
  const localReports = useLocalRatingReports(
    tournament.id,
    showLocal && localAvailable && view === "table",
  );
  const locals = useMemo(
    () =>
      showLocal && localAvailable && localReports.data
        ? localStandings(localReports.data)
        : undefined,
    [showLocal, localAvailable, localReports.data],
  );
  const crosstable = useCrosstable(tournament.id, afterRound, byRound);
  // The filter lives in the address, so it's still there after printing.
  const category = parseCategory(search);
  const filtered = view === "table" && isActive(category);
  const categoryStandings = useCategoryStandings(tournament.id, afterRound, category, filtered);
  const setCategory = (next: Category) =>
    setSearch(
      (old) => {
        writeCategory(old, next);
        return old;
      },
      { replace: true },
    );
  const reports = useRatingReports(tournament.id, afterRound, showChange && view === "table");
  const changes = useMemo(
    () =>
      showChange && reports.data
        ? new Map(reports.data.map((r) => [r.player, r.change]))
        : undefined,
    [showChange, reports.data],
  );
  const players = useMemo(
    () =>
      new Map(
        tournament.players.map((p) => [
          p.id,
          // FIDE titles are chess titles: none in a checkers tournament.
          tournament.settings.timeControl === "checkers" ? { ...p, title: null } : p,
        ]),
      ),
    [tournament.players, tournament.settings.timeControl],
  );
  const forfeitWithdrawn = useMemo(
    () =>
      new Set(
        tournament.withdrawals
          .filter((w) => w.treatment === "forfeitRemaining")
          .map((w) => w.player),
      ),
    [tournament.withdrawals],
  );
  const counted = crosstable.data?.afterRound ?? 0;
  const cycles = crosstable.data?.gamesPerPair ?? 1;

  return (
    <>
      <header className="flex flex-wrap items-end justify-between gap-4">
        <h1 className="font-semibold text-2xl">{t("standings.title")}</h1>
        <div className="flex flex-wrap items-end gap-4">
          {byRound && (
            <RoundPicker tournament={tournament} value={afterRound} onChange={setAfterRound} />
          )}
          {
            <PrintButton
              // Remounted per view, so the dialog preselects the printout on screen.
              key={view}
              tournament={tournament.id}
              kinds={[
                ...(view === "table" || view === "statistics"
                  ? (["standings", "crosstable", "colors"] as const)
                  : view === "colors"
                    ? (["colors", "standings", "crosstable"] as const)
                    : (["crosstable", "standings", "colors"] as const)),
                "playerList",
                "report",
              ]}
              defaults={{
                round: afterRound,
                results: false,
                ratingChange: showChange,
                localRating: showLocal,
                byStartNumber: crossOrder === "startNumber",
              }}
              category={filtered ? category : null}
              localAvailable={localAvailable}
            />
          }
          <ToggleGroup
            type="single"
            variant="outline"
            aria-label={t("standings.view.label")}
            value={view}
            onValueChange={(value) => {
              const next = VIEWS.find((v) => v === value);
              if (!next) return;
              const address = new URLSearchParams(next === "table" ? {} : { view: next });
              writeCategory(address, category);
              setSearch(address, { replace: true });
            }}
          >
            <ToggleGroupItem value="table" className="px-3">
              {t("standings.view.table")}
            </ToggleGroupItem>
            <ToggleGroupItem value="crosstable" className="px-3">
              {t("standings.view.crosstable")}
            </ToggleGroupItem>
            <ToggleGroupItem value="colors" className="px-3">
              {t("standings.view.colors")}
            </ToggleGroupItem>
            <ToggleGroupItem value="statistics" className="px-3">
              {t("standings.view.statistics")}
            </ToggleGroupItem>
          </ToggleGroup>
        </div>
      </header>

      {view === "colors" && <ColorsTable tournament={tournament} players={players} />}
      {view === "statistics" && (
        <StatisticsSection
          tournament={tournament}
          players={players}
          locale={INTL_LOCALE[language]}
        />
      )}
      {byRound && crosstable.isPending && (
        <p className="text-muted-foreground">{t("app.loading")}</p>
      )}
      {byRound && crosstable.isError && (
        <p role="alert" className="text-destructive">
          {errorMessage(t, crosstable.error)}
        </p>
      )}
      {byRound && crosstable.data && (
        <>
          <div className="flex flex-wrap items-center justify-between gap-3">
            <CountedRounds afterRound={counted} />
            {view === "table" && localBeforeShown && (
              <label className="flex cursor-pointer items-center gap-2 text-sm">
                <input
                  type="checkbox"
                  className="size-4 accent-primary"
                  checked={showLocalBefore}
                  onChange={(e) => setShowLocalBefore(e.target.checked)}
                />
                {t("tournaments.showLocalBefore")}
              </label>
            )}
            {view === "table" && isFideRated(tournament.settings) && (
              <label className="flex cursor-pointer items-center gap-2 text-sm">
                <input
                  type="checkbox"
                  className="size-4 accent-primary"
                  checked={showChange}
                  onChange={(e) => setShowChange(e.target.checked)}
                />
                {t("ratings.showInStandings")}
              </label>
            )}
            {view === "crosstable" && (
              <ToggleGroup
                type="single"
                variant="outline"
                size="sm"
                aria-label={t("standings.order.label")}
                value={crossOrder}
                onValueChange={(value) => {
                  if (value === "place" || value === "startNumber") setCrossOrder(value);
                }}
              >
                <ToggleGroupItem value="place" className="px-3">
                  {t("standings.order.place")}
                </ToggleGroupItem>
                <ToggleGroupItem value="startNumber" className="px-3">
                  {t("standings.order.startNumber")}
                </ToggleGroupItem>
              </ToggleGroup>
            )}
            {view === "table" && localAvailable && (
              <label className="flex cursor-pointer items-center gap-2 text-sm">
                <input
                  type="checkbox"
                  className="size-4 accent-primary"
                  checked={showLocal}
                  onChange={(e) => setShowLocal(e.target.checked)}
                />
                {t("localRatings.showInStandings")}
              </label>
            )}
          </div>
          {view === "table" && (
            <CategoryFilterBar
              players={tournament.players}
              value={category}
              onChange={setCategory}
            />
          )}
          {filtered && categoryStandings.isError && (
            <p role="alert" className="text-destructive">
              {errorMessage(t, categoryStandings.error)}
            </p>
          )}
          {view === "table" && filtered && !categoryStandings.data ? (
            categoryStandings.isPending && (
              <p className="text-muted-foreground">{t("app.loading")}</p>
            )
          ) : view === "table" ? (
            <StandingsTable
              category={filtered ? categoryStandings.data?.places : undefined}
              crosstable={crosstable.data}
              players={players}
              tiebreaks={tournament.settings.tiebreaks}
              timeControl={tournament.settings.timeControl}
              withdrawn={forfeitWithdrawn}
              medals={showMedals && isFinal}
              ratingChanges={changes}
              localRatings={locals}
              checkersRatings={checkersRatingsOf(tournament)}
              localBefore={showLocalBefore ? localBefore.data : undefined}
              locale={INTL_LOCALE[language]}
            />
          ) : (
            <OrderedCrosstable
              crosstable={crosstable.data}
              players={players}
              order={crossOrder}
              roundsPerCycle={Math.max(1, Math.round(tournament.roundCount / cycles))}
            />
          )}
          {filtered && categoryStandings.data && (
            <CategoryNotes standings={categoryStandings.data} />
          )}
          {!filtered && crosstable.data.annulled.length > 0 && (
            <section className="grid gap-1" aria-labelledby="annulled-title">
              <h2 id="annulled-title" className="font-medium text-sm">
                {t("standings.annulled")}
              </h2>
              <ul className="text-muted-foreground text-sm">
                {crosstable.data.annulled.map((id) => {
                  const p = players.get(id);
                  return <li key={id}>{p && displayName(p)}</li>;
                })}
              </ul>
            </section>
          )}
        </>
      )}
    </>
  );
}

/** What a filtered table leaves out. */
function CategoryNotes({ standings }: { standings: CategoryStandings }) {
  const { t } = useTranslation();
  return (
    <div className="grid gap-1 text-muted-foreground text-sm">
      {standings.places.length === 0 && <p>{t("standings.category.none")}</p>}
      {standings.notFilledIn > 0 && (
        <p>
          {t("standings.category.notFilledIn", {
            count: standings.notFilledIn,
            details: neededDetails(t, standings.filter),
          })}
        </p>
      )}
      <p>{t("standings.category.note")}</p>
    </div>
  );
}

function StatisticsSection({
  tournament,
  players,
  locale,
}: {
  tournament: Tournament;
  players: ReadonlyMap<TournamentPlayerId, TournamentPlayer>;
  locale: string;
}) {
  const { t } = useTranslation();
  const statistics = useTournamentStatistics(tournament.id);
  if (statistics.isPending) return <p className="text-muted-foreground">{t("app.loading")}</p>;
  if (statistics.isError)
    return (
      <p role="alert" className="text-destructive">
        {errorMessage(t, statistics.error)}
      </p>
    );
  return (
    <TournamentStatisticsView
      statistics={statistics.data}
      players={players}
      performance={isFideRated(tournament.settings)}
      mixedGames={tournament.settings.mixedGames}
      locale={locale}
    />
  );
}

/** The crosstable (grid or Swiss) in the chosen row order. */
function OrderedCrosstable({
  crosstable,
  players,
  order,
  roundsPerCycle,
}: {
  crosstable: CrosstableData;
  players: ReadonlyMap<TournamentPlayerId, TournamentPlayer>;
  order: CrosstableOrder;
  roundsPerCycle: number;
}) {
  const { rows, labels } = orderCrosstable(
    crosstable.rows,
    (row) => players.get(row.standing.player)?.startNumber ?? null,
    order,
  );
  const ordered = { ...crosstable, rows };
  return crosstable.swiss ? (
    <SwissCrosstable crosstable={ordered} players={players} labels={labels} />
  ) : (
    <CrosstableGrid
      crosstable={ordered}
      players={players}
      roundsPerCycle={roundsPerCycle}
      labels={labels}
    />
  );
}
