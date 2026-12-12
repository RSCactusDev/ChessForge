import { ArrowLeft } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Link, useParams } from "react-router";
import { useLanguage } from "@/features/settings/queries";
import { RatingsTable } from "@/features/tournaments/components/RatingsTable";
import { CountedRounds, RoundPicker } from "@/features/tournaments/components/RoundPicker";
import { useRatingReports, useSetKFactor, useTournament } from "@/features/tournaments/queries";
import { unconfirmedKCount } from "@/features/tournaments/ratings";
import type { TournamentDetails_Serialize as Tournament } from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { INTL_LOCALE } from "@/lib/language";

export function RatingsPage() {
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
      {tournament.data && <Ratings tournament={tournament.data} />}
    </section>
  );
}

function Ratings({ tournament }: { tournament: Tournament }) {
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
            className={unconfirmed > 0 ? "text-amber-400 text-sm" : "text-muted-foreground text-sm"}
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
