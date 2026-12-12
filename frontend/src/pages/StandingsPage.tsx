import { ArrowLeft } from "lucide-react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { Link, useParams, useSearchParams } from "react-router";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { CrosstableGrid } from "@/features/tournaments/components/CrosstableGrid";
import { StandingsTable } from "@/features/tournaments/components/StandingsTable";
import { useCrosstable, useTournament } from "@/features/tournaments/queries";
import type { TournamentDetails_Serialize as Tournament } from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { displayName } from "@/lib/names";

const LATEST = "latest";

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
  const [round, setRound] = useState<string>(LATEST);
  const afterRound = round === LATEST ? null : Number(round);
  const crosstable = useCrosstable(tournament.id, afterRound);

  const closed = tournament.rounds.filter((r) => r.status === "closed").map((r) => r.number);
  const lastClosed = closed.at(-1) ?? 0;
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
          {closed.length > 0 && (
            <div className="grid gap-1.5">
              <Label htmlFor="standings-round">{t("standings.afterRound")}</Label>
              <Select value={round} onValueChange={setRound}>
                <SelectTrigger id="standings-round" className="w-60">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={LATEST}>
                    {t("standings.latest", { number: lastClosed })}
                  </SelectItem>
                  {[...closed].reverse().map((n) => (
                    <SelectItem key={n} value={String(n)}>
                      {t("standings.roundOption", { number: n })}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
          )}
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
          <p className="text-muted-foreground text-sm">
            {counted === 0
              ? t("standings.noneClosed")
              : counted === 1
                ? t("standings.countingOne")
                : t("standings.counting", { number: counted })}
          </p>
          {view === "table" ? (
            <StandingsTable
              crosstable={crosstable.data}
              players={players}
              tiebreaks={tournament.settings.tiebreaks}
              timeControl={tournament.settings.timeControl}
              withdrawn={forfeitWithdrawn}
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
