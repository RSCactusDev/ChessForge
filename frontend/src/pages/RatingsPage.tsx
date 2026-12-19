import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useParams } from "react-router";
import { BackLink } from "@/components/BackLink";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { LocalReportTable } from "@/features/local-ratings/components/LocalReportTable";
import { reportsByTimeControl } from "@/features/local-ratings/lib";
import { useLocalRatingReports } from "@/features/local-ratings/queries";
import { useLanguage } from "@/features/settings/queries";
import { TournamentGroupTabs } from "@/features/tournaments/components/GroupTabs";
import { RatingsTable } from "@/features/tournaments/components/RatingsTable";
import { CountedRounds, RoundPicker } from "@/features/tournaments/components/RoundPicker";
import { orderedPlayers } from "@/features/tournaments/lib";
import { useRatingReports, useSetKFactor, useTournament } from "@/features/tournaments/queries";
import { unconfirmedKCount } from "@/features/tournaments/ratings";
import type { TournamentDetails_Serialize as Tournament } from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { INTL_LOCALE } from "@/lib/language";
import { displayName } from "@/lib/names";
import { isFideRated } from "@/lib/timeControl";

export function RatingsPage() {
  const { t } = useTranslation();
  const id = Number(useParams().id);
  const tournament = useTournament(id);

  return (
    <section className="grid gap-5">
      <BackLink to={`/tournaments/${id}`}>
        {tournament.data?.settings.name ?? t("rounds.back")}
      </BackLink>
      <TournamentGroupTabs id={id} to={(other) => `/tournaments/${other}/ratings`} />
      {tournament.isPending && <p className="text-muted-foreground">{t("app.loading")}</p>}
      {tournament.isError && (
        <p role="alert" className="text-destructive">
          {errorMessage(t, tournament.error)}
        </p>
      )}
      {tournament.data && <Ratings tournament={tournament.data} />}
    </section>
  );
}

function Ratings({ tournament }: { tournament: Tournament }) {
  const { t } = useTranslation();
  const fide = isFideRated(tournament.settings);
  const [kind, setKind] = useState<"fide" | "local">(fide ? "fide" : "local");

  if (!fide) return <LocalRatings tournament={tournament} />;
  return (
    <>
      <ToggleGroup
        type="single"
        variant="outline"
        aria-label={t("ratings.kind")}
        value={kind}
        onValueChange={(value) => {
          if (value === "fide" || value === "local") setKind(value);
        }}
        className="w-fit"
      >
        <ToggleGroupItem value="fide" className="px-3">
          {t("ratings.kinds.fide")}
        </ToggleGroupItem>
        <ToggleGroupItem value="local" className="px-3">
          {t("ratings.kinds.local")}
        </ToggleGroupItem>
      </ToggleGroup>
      {kind === "fide" ? (
        <FideRatings tournament={tournament} />
      ) : (
        <LocalRatings tournament={tournament} />
      )}
    </>
  );
}

function LocalRatings({ tournament }: { tournament: Tournament }) {
  const { t } = useTranslation();
  const { data: language = "lt" } = useLanguage();
  const reports = useLocalRatingReports(tournament.id, true);
  const players = orderedPlayers(tournament.players).map((p) => ({
    id: p.id,
    startNumber: p.startNumber,
    name: displayName(p),
  }));
  const note = !tournament.settings.ratedLocally
    ? t("localRatings.notRated")
    : tournament.status === "finished"
      ? t("localRatings.counted")
      : t("localRatings.estimate");

  return (
    <>
      <h1 className="font-semibold text-2xl">{t("localRatings.tournamentTitle")}</h1>
      <p
        className={
          tournament.settings.ratedLocally
            ? "text-muted-foreground text-sm"
            : "text-sm text-warning"
        }
      >
        {note}
      </p>
      {reports.isPending && <p className="text-muted-foreground">{t("app.loading")}</p>}
      {reports.isError && (
        <p role="alert" className="text-destructive">
          {errorMessage(t, reports.error)}
        </p>
      )}
      {reports.data &&
        (reports.data.length === 0 ? (
          <p className="text-muted-foreground">{t("localRatings.noGames")}</p>
        ) : (
          reportsByTimeControl(reports.data).map(([timeControl, group], _, all) => (
            <section key={timeControl} className="grid gap-2">
              {all.length > 1 && (
                <h2 className="font-semibold text-lg">
                  {t(`tournaments.timeControl.${timeControl}`)}
                </h2>
              )}
              <LocalReportTable reports={group} players={players} locale={INTL_LOCALE[language]} />
            </section>
          ))
        ))}
    </>
  );
}

function FideRatings({ tournament }: { tournament: Tournament }) {
  const { t } = useTranslation();
  const { data: language = "lt" } = useLanguage();
  const [afterRound, setAfterRound] = useState<number | null>(null);
  const reports = useRatingReports(tournament.id, afterRound);
  const setK = useSetKFactor(tournament.id);
  const unconfirmed = reports.data ? unconfirmedKCount(reports.data) : 0;

  return (
    <>
      <header className="flex flex-wrap items-end justify-between gap-4">
        <h1 className="font-semibold text-2xl">{t("ratings.title")}</h1>
        <RoundPicker tournament={tournament} value={afterRound} onChange={setAfterRound} />
      </header>
      <p className="text-muted-foreground text-sm">{t("ratings.estimate")}</p>

      {reports.isPending && <p className="text-muted-foreground">{t("app.loading")}</p>}
      {reports.isError && (
        <p role="alert" className="text-destructive">
          {errorMessage(t, reports.error)}
        </p>
      )}
      {reports.data && (
        <>
          <CountedRounds
            afterRound={afterRound ?? tournament.rounds.filter((r) => r.status === "closed").length}
          />
          <p
            className={unconfirmed > 0 ? "text-warning text-sm" : "text-muted-foreground text-sm"}
            aria-live="polite"
          >
            {unconfirmed > 0
              ? t("ratings.unconfirmed", { count: unconfirmed })
              : t("ratings.allConfirmed")}
          </p>
          {setK.isError && (
            <p role="alert" className="text-destructive text-sm">
              {errorMessage(t, setK.error)}
            </p>
          )}
          <RatingsTable
            reports={reports.data}
            players={tournament.players}
            locale={INTL_LOCALE[language]}
            busy={setK.isPending}
            onSetK={(player, kFactor) => setK.mutate({ player, kFactor })}
          />
        </>
      )}
    </>
  );
}
