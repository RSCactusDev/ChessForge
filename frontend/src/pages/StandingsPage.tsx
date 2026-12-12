import { ArrowLeft } from "lucide-react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { Link, useParams, useSearchParams } from "react-router";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { useLanguage } from "@/features/settings/queries";
import { CrosstableGrid } from "@/features/tournaments/components/CrosstableGrid";
import { CountedRounds, RoundPicker } from "@/features/tournaments/components/RoundPicker";
import { StandingsTable } from "@/features/tournaments/components/StandingsTable";
import { PrintButton } from "@/features/tournaments/print/PrintDialog";
import { useCrosstable, useRatingReports, useTournament } from "@/features/tournaments/queries";
import type { TournamentDetails_Serialize as Tournament } from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { INTL_LOCALE } from "@/lib/language";
import { displayName } from "@/lib/names";

export function StandingsPage() {
  const { t } = useTranslation();
  const id = Number(useParams().id);
  const tournament = useTournament(id);

  return (
    <section className="grid gap-5">
      <Link
        to={`/tournaments/${id}`}
        className="inline-flex w-fit items-center gap-1 text-muted-foreground text-sm hover:text-foreground"
      >
        <ArrowLeft className="size-4" aria-hidden />
        {tournament.data?.settings.name ?? t("rounds.back")}
      </Link>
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

function Standings({ tournament }: { tournament: Tournament }) {
  const { t } = useTranslation();
  const [search, setSearch] = useSearchParams();
  const view = search.get("view") === "crosstable" ? "crosstable" : "table";
  const { data: language = "lt" } = useLanguage();
  // `?round=n` opens the table after that closed round (e.g. from a round page); else the latest.
  const [afterRound, setAfterRound] = useState<number | null>(() => {
    const round = Number(search.get("round"));
    const closed = tournament.rounds.some((r) => r.number === round && r.status === "closed");
    return closed ? round : null;
  });
  const [showChange, setShowChange] = useState(false);
  const crosstable = useCrosstable(tournament.id, afterRound);
  const reports = useRatingReports(tournament.id, afterRound, showChange && view === "table");
  const changes = useMemo(
    () =>
      showChange && reports.data
        ? new Map(reports.data.map((r) => [r.player, r.change]))
        : undefined,
    [showChange, reports.data],
  );
  const players = useMemo(
    () => new Map(tournament.players.map((p) => [p.id, p])),
    [tournament.players],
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
          <RoundPicker tournament={tournament} value={afterRound} onChange={setAfterRound} />
          <PrintButton
            // Remounted per view, so the dialog preselects the printout on screen.
            key={view}
            tournament={tournament.id}
            kinds={view === "table" ? ["standings", "crosstable"] : ["crosstable", "standings"]}
            defaults={{ round: afterRound, results: false, ratingChange: showChange }}
          />
          <ToggleGroup
            type="single"
            variant="outline"
            aria-label={t("standings.view.label")}
            value={view}
            onValueChange={(value) => {
              if (value === "table" || value === "crosstable") {
                setSearch(value === "table" ? {} : { view: value }, { replace: true });
              }
            }}
          >
            <ToggleGroupItem value="table" className="px-3">
              {t("standings.view.table")}
            </ToggleGroupItem>
            <ToggleGroupItem value="crosstable" className="px-3">
              {t("standings.view.crosstable")}
            </ToggleGroupItem>
          </ToggleGroup>
        </div>
      </header>

      {crosstable.isPending && <p className="text-muted-foreground">{t("app.loading")}</p>}
      {crosstable.isError && (
        <p role="alert" className="text-destructive">
          {errorMessage(t, crosstable.error)}
        </p>
      )}
      {crosstable.data && (
        <>
          <div className="flex flex-wrap items-center justify-between gap-3">
            <CountedRounds afterRound={counted} />
            {view === "table" && (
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
          </div>
          {view === "table" ? (
            <StandingsTable
              crosstable={crosstable.data}
              players={players}
              tiebreaks={tournament.settings.tiebreaks}
              timeControl={tournament.settings.timeControl}
              withdrawn={forfeitWithdrawn}
              ratingChanges={changes}
              locale={INTL_LOCALE[language]}
            />
          ) : (
            <CrosstableGrid
              crosstable={crosstable.data}
              players={players}
              roundsPerCycle={Math.max(1, Math.round(tournament.roundCount / cycles))}
            />
          )}
          {crosstable.data.annulled.length > 0 && (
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
