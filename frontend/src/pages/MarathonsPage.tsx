import { Plus } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useNavigate } from "react-router";
import { Button } from "@/components/ui/button";
import { MarathonSettingsDialog } from "@/features/marathons/components/MarathonSettingsDialog";
import { MarathonsTable } from "@/features/marathons/components/MarathonsTable";
import { useMarathons } from "@/features/marathons/queries";
import { errorMessage } from "@/lib/errors";

export function MarathonsPage() {
  const { t } = useTranslation();
  const marathons = useMarathons();
  const navigate = useNavigate();
  const [creating, setCreating] = useState(false);

  return (
    <section className="grid gap-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="grid gap-1">
          <h1 className="font-semibold text-2xl">{t("marathons.title")}</h1>
          <p className="text-muted-foreground text-sm">{t("marathons.intro")}</p>
        </div>
        <Button onClick={() => setCreating(true)}>
          <Plus />
          {t("marathons.new")}
        </Button>
      </div>

      {marathons.isPending && <p className="text-muted-foreground">{t("app.loading")}</p>}
      {marathons.isError && (
        <p role="alert" className="text-destructive">
          {errorMessage(t, marathons.error)}
        </p>
      )}
      {marathons.data?.length === 0 && (
        <p className="text-muted-foreground">{t("marathons.empty")}</p>
      )}
      {marathons.data && marathons.data.length > 0 && <MarathonsTable marathons={marathons.data} />}

      <MarathonSettingsDialog
        open={creating}
        marathon={null}
        onOpenChange={setCreating}
        onSaved={(created) => navigate(`/marathons/${created.id}`)}
      />
    </section>
  );
}
