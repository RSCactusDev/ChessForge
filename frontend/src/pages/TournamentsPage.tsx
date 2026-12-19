import { Layers, Plus, X } from "lucide-react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useNavigate } from "react-router";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { useLanguage } from "@/features/settings/queries";
import { JoinTournamentsDialog } from "@/features/tournaments/components/JoinTournamentsDialog";
import { TournamentSettingsDialog } from "@/features/tournaments/components/TournamentSettingsDialog";
import { TournamentsTable } from "@/features/tournaments/components/TournamentsTable";
import {
  filterRows,
  NO_FILTER,
  type RowFilter,
  tournamentRows,
} from "@/features/tournaments/groups";
import { useEvents, useTournaments } from "@/features/tournaments/queries";
import { errorMessage } from "@/lib/errors";
import { INTL_LOCALE } from "@/lib/language";

const STATUSES = ["all", "draft", "started", "finished"] as const;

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
  const [filter, setFilter] = useState<RowFilter>(NO_FILTER);
  const shown = useMemo(() => filterRows(rows, filter), [rows, filter]);
  const filtered = filter.status !== "all" || filter.from !== "" || filter.to !== "";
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
        <>
          <div className="flex flex-wrap items-end gap-3">
            <ToggleGroup
              type="single"
              variant="outline"
              size="sm"
              aria-label={t("tournaments.filter.status")}
              value={filter.status}
              onValueChange={(value) => {
                const status = STATUSES.find((s) => s === value);
                if (status) setFilter((f) => ({ ...f, status }));
              }}
            >
              {STATUSES.map((s) => (
                <ToggleGroupItem key={s} value={s} className="px-3">
                  {s === "all" ? t("tournaments.filter.all") : t(`tournaments.status.${s}`)}
                </ToggleGroupItem>
              ))}
            </ToggleGroup>
            <div className="grid gap-1">
              <Label htmlFor="filter-from" className="text-muted-foreground text-xs">
                {t("tournaments.filter.from")}
              </Label>
              <Input
                id="filter-from"
                type="date"
                className="h-8 w-40"
                value={filter.from}
                onChange={(e) => setFilter((f) => ({ ...f, from: e.target.value }))}
              />
            </div>
            <div className="grid gap-1">
              <Label htmlFor="filter-to" className="text-muted-foreground text-xs">
                {t("tournaments.filter.to")}
              </Label>
              <Input
                id="filter-to"
                type="date"
                className="h-8 w-40"
                value={filter.to}
                onChange={(e) => setFilter((f) => ({ ...f, to: e.target.value }))}
              />
            </div>
            {filtered && (
              <Button variant="ghost" size="sm" onClick={() => setFilter(NO_FILTER)}>
                <X />
                {t("tournaments.filter.clear")}
              </Button>
            )}
            {filtered && (
              <span className="text-muted-foreground text-sm">
                {t("tournaments.filter.shown", { count: shown.length, total: rows.length })}
              </span>
            )}
          </div>
          {shown.length === 0 ? (
            <p className="text-muted-foreground">{t("tournaments.filter.none")}</p>
          ) : (
            <TournamentsTable rows={shown} locale={INTL_LOCALE[language]} />
          )}
        </>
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
