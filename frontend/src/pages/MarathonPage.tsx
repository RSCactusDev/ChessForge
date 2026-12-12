import { ArrowLeft, ListPlus, Plus, Settings, Trash2, X } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Link, useNavigate, useParams } from "react-router";
import { Button } from "@/components/ui/button";
import { AddStageDialog } from "@/features/marathons/components/AddStageDialog";
import { MarathonPrintButton } from "@/features/marathons/components/MarathonPrintButton";
import { MarathonSettingsDialog } from "@/features/marathons/components/MarathonSettingsDialog";
import { MarathonStandingsTable } from "@/features/marathons/components/MarathonStandingsTable";
import { stageProgress } from "@/features/marathons/lib";
import {
  useAddStage,
  useDeleteMarathon,
  useMarathon,
  useMarathonStandings,
  useRemoveStage,
} from "@/features/marathons/queries";
import { useLanguage } from "@/features/settings/queries";
import { ConfirmDialog } from "@/features/tournaments/components/ConfirmDialog";
import { StatusBadge } from "@/features/tournaments/components/StatusBadge";
import { TournamentSettingsDialog } from "@/features/tournaments/components/TournamentSettingsDialog";
import { formatDateRange } from "@/features/tournaments/lib";
import { useTournaments } from "@/features/tournaments/queries";
import { errorMessage } from "@/lib/errors";
import { INTL_LOCALE } from "@/lib/language";

type Dialog = "settings" | "addStage" | "newTournament" | "delete" | null;

export function MarathonPage() {
  const { t } = useTranslation();
  const id = Number(useParams().id);
  const navigate = useNavigate();
  const { data: language = "lt" } = useLanguage();
  const locale = INTL_LOCALE[language];
  const marathon = useMarathon(id);
  const standings = useMarathonStandings(id);
  const tournaments = useTournaments();
  const addStage = useAddStage(id);
  const removeStage = useRemoveStage(id);
  const remove = useDeleteMarathon(id);
  const [dialog, setDialog] = useState<Dialog>(null);
  const close = (open: boolean) => {
    if (!open) setDialog(null);
  };

  const back = (
    <Link
      to="/marathons"
      className="inline-flex w-fit items-center gap-1 text-muted-foreground text-sm hover:text-foreground"
    >
      <ArrowLeft className="size-4" aria-hidden />
      {t("marathons.page.back")}
    </Link>
  );

  if (marathon.isPending) return <p className="text-muted-foreground">{t("app.loading")}</p>;
  if (marathon.isError) {
    return (
      <section className="grid gap-4">
        {back}
        <p role="alert" className="text-destructive">
          {errorMessage(t, marathon.error)}
        </p>
      </section>
    );
  }

  const m = marathon.data;
  const summaries = new Map((tournaments.data ?? []).map((s) => [s.id, s]));
  const progress = new Map((standings.data?.stages ?? []).map((s) => [s.tournament, s]));
  const choices = (tournaments.data ?? [])
    .filter((s) => !m.stages.includes(s.id))
    .map((s) => ({
      id: s.id,
      name: s.name,
      detail: formatDateRange(s.startDate, s.endDate, locale),
    }));

  return (
    <section className="grid gap-6">
      {back}
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="grid gap-1">
          <h1 className="font-semibold text-2xl">{m.settings.name}</h1>
          <p className="text-muted-foreground text-sm">
            {t(`marathons.scoring.${m.settings.scoring}`)}
            {m.settings.scoring === "placePoints" &&
              ` · ${t("marathons.page.placePointsList", { list: m.settings.placePoints.join("-") })}`}
          </p>
        </div>
        <div className="flex flex-wrap gap-2">
          <Button variant="outline" onClick={() => setDialog("settings")}>
            <Settings />
            {t("marathons.page.settings")}
          </Button>
          <Button variant="outline" onClick={() => setDialog("delete")}>
            <Trash2 />
            {t("marathons.page.delete")}
          </Button>
        </div>
      </div>

      <div className="grid gap-3">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <h2 className="font-semibold text-lg">{t("marathons.page.stages")}</h2>
          <div className="flex flex-wrap gap-2">
            <Button variant="outline" onClick={() => setDialog("addStage")}>
              <ListPlus />
              {t("marathons.page.addExisting")}
            </Button>
            <Button onClick={() => setDialog("newTournament")}>
              <Plus />
              {t("marathons.page.newTournament")}
            </Button>
          </div>
        </div>
        {m.stages.length === 0 ? (
          <p className="text-muted-foreground text-sm">{t("marathons.page.noStages")}</p>
        ) : (
          <ol className="grid gap-1">
            {m.stages.map((stageId, i) => {
              const summary = summaries.get(stageId);
              const stage = progress.get(stageId);
              const counted = stage ? stageProgress(stage) : null;
              return (
                <li
                  key={stageId}
                  className="flex flex-wrap items-center gap-3 rounded-md border px-3 py-2 text-sm"
                >
                  <span className="w-6 text-right text-muted-foreground tabular-nums">
                    {i + 1}.
                  </span>
                  <Link to={`/tournaments/${stageId}`} className="font-medium hover:underline">
                    {summary?.name ?? stage?.name ?? `#${stageId}`}
                  </Link>
                  {summary && (
                    <span className="text-muted-foreground">
                      {formatDateRange(summary.startDate, summary.endDate, locale)}
                    </span>
                  )}
                  {summary && <StatusBadge status={summary.status} />}
                  <span className="text-muted-foreground">
                    {counted
                      ? t("marathons.page.counted", { progress: counted })
                      : t("marathons.page.notCounted")}
                  </span>
                  <Button
                    variant="ghost"
                    size="icon"
                    className="ml-auto size-7"
                    disabled={removeStage.isPending}
                    onClick={() => removeStage.mutate(stageId)}
                    title={t("marathons.page.removeStage")}
                    aria-label={t("marathons.page.removeStageNamed", {
                      name: summary?.name ?? stage?.name ?? "",
                    })}
                  >
                    <X />
                  </Button>
                </li>
              );
            })}
          </ol>
        )}
        {(removeStage.isError || addStage.isError) && (
          <p role="alert" className="text-destructive text-sm">
            {errorMessage(t, removeStage.error ?? addStage.error)}
          </p>
        )}
      </div>

      <div className="grid gap-3">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <h2 className="font-semibold text-lg">{t("marathons.page.standings")}</h2>
          {standings.data && standings.data.rows.length > 0 && (
            <MarathonPrintButton marathon={id} />
          )}
        </div>
        {standings.isPending && <p className="text-muted-foreground">{t("app.loading")}</p>}
        {standings.isError && (
          <p role="alert" className="text-destructive">
            {errorMessage(t, standings.error)}
          </p>
        )}
        {standings.data &&
          (standings.data.rows.length === 0 ? (
            <p className="text-muted-foreground text-sm">{t("marathons.page.noResults")}</p>
          ) : (
            <>
              <p className="text-muted-foreground text-sm">{t("marathons.page.tiebreakNote")}</p>
              <div className="overflow-x-auto">
                <MarathonStandingsTable standings={standings.data} />
              </div>
            </>
          ))}
      </div>

      <MarathonSettingsDialog open={dialog === "settings"} marathon={m} onOpenChange={close} />
      <AddStageDialog
        open={dialog === "addStage"}
        onOpenChange={close}
        marathonId={id}
        choices={choices}
      />
      <TournamentSettingsDialog
        open={dialog === "newTournament"}
        tournament={null}
        onOpenChange={close}
        onSaved={(created) =>
          addStage.mutate(created.id, {
            onSuccess: () => navigate(`/tournaments/${created.id}`),
          })
        }
      />
      <ConfirmDialog
        open={dialog === "delete"}
        onOpenChange={close}
        title={t("marathons.delete.title")}
        description={t("marathons.delete.description")}
        confirm={t("marathons.delete.confirm")}
        destructive
        pending={remove.isPending}
        error={remove.error}
        onConfirm={() => remove.mutate(undefined, { onSuccess: () => navigate("/marathons") })}
      />
    </section>
  );
}
