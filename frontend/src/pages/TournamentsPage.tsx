import { Plus } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useNavigate } from "react-router";
import { Button } from "@/components/ui/button";
import { useLanguage } from "@/features/settings/queries";
import { TournamentSettingsDialog } from "@/features/tournaments/components/TournamentSettingsDialog";
import { TournamentsTable } from "@/features/tournaments/components/TournamentsTable";
import { useTournaments } from "@/features/tournaments/queries";
import { errorMessage } from "@/lib/errors";
import { INTL_LOCALE } from "@/lib/language";

export function TournamentsPage() {
  const { t } = useTranslation();
  const { data: language = "lt" } = useLanguage();
  const tournaments = useTournaments();
  const navigate = useNavigate();
  const [creating, setCreating] = useState(false);

  return (
    <section className="grid gap-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h1 className="font-semibold text-2xl">{t("tournaments.title")}</h1>
        <Button onClick={() => setCreating(true)}>
          <Plus />
          {t("tournaments.new")}
        </Button>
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
        <TournamentsTable tournaments={tournaments.data} locale={INTL_LOCALE[language]} />
      )}

      <TournamentSettingsDialog
        open={creating}
        tournament={null}
        onOpenChange={setCreating}
        onSaved={(created) => navigate(`/tournaments/${created.id}`)}
      />
    </section>
  );
}
