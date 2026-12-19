import { Layers, Plus } from "lucide-react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useNavigate } from "react-router";
import { Button } from "@/components/ui/button";
import { useLanguage } from "@/features/settings/queries";
import { JoinTournamentsDialog } from "@/features/tournaments/components/JoinTournamentsDialog";
import { TournamentSettingsDialog } from "@/features/tournaments/components/TournamentSettingsDialog";
import { TournamentsTable } from "@/features/tournaments/components/TournamentsTable";
import { tournamentRows } from "@/features/tournaments/groups";
import { useEvents, useTournaments } from "@/features/tournaments/queries";
import { errorMessage } from "@/lib/errors";
import { INTL_LOCALE } from "@/lib/language";

export function TournamentsPage() {
  const { t } = useTranslation();
  const { data: language = "lt" } = useLanguage();
  const tournaments = useTournaments();
  const navigate = useNavigate();
  const [creating, setCreating] = useState(false);
  const [joining, setJoining] = useState(false);
  const events = useEvents();
  const rows = useMemo(
    () => tournamentRows(tournaments.data ?? [], events.data ?? []),
    [tournaments.data, events.data],
  );
  const inEvent = new Set((events.data ?? []).flatMap((e) => e.groups.map((g) => g.tournament)));
  const joinable = (tournaments.data ?? []).filter((t) => !inEvent.has(t.id));

  return (
    <section className="grid gap-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h1 className="font-semibold text-2xl">{t("tournaments.title")}</h1>
        <div className="flex flex-wrap gap-2">
          {joinable.length >= 2 && (
            <Button variant="outline" onClick={() => setJoining(true)}>
              <Layers />
              {t("groups.join.button")}
            </Button>
          )}
          <Button onClick={() => setCreating(true)}>
            <Plus />
            {t("tournaments.new")}
          </Button>
        </div>
      </div>

      {tournaments.isPending && <p className="text-muted-foreground">{t("app.loading")}</p>}
      {tournaments.isError && (
        <p role="alert" className="text-destructive">
          {errorMessage(t, tournaments.error)}
        </p>
      )}
      {tournaments.data?.length === 0 && (
        <p className="text-muted-foreground">{t("tournaments.empty")}</p>
      )}
      {tournaments.data && tournaments.data.length > 0 && (
        <TournamentsTable rows={rows} locale={INTL_LOCALE[language]} />
      )}

      <JoinTournamentsDialog open={joining} onOpenChange={setJoining} tournaments={joinable} />
      <TournamentSettingsDialog
        open={creating}
        tournament={null}
        onOpenChange={setCreating}
        onSaved={(created) => navigate(`/tournaments/${created.id}`)}
      />
    </section>
  );
}
