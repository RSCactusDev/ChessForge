import { ChartLine, Plus, Search } from "lucide-react";
import { useCallback, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { Link } from "react-router";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { localRatingByPlayer, TIME_CONTROLS } from "@/features/local-ratings/lib";
import { useLocalRatings } from "@/features/local-ratings/queries";
import { DeletePlayerDialog } from "@/features/players/components/DeletePlayerDialog";
import { FideListPanel } from "@/features/players/components/FideListPanel";
import { PlayerFormDialog } from "@/features/players/components/PlayerFormDialog";
import { PlayersTable } from "@/features/players/components/PlayersTable";
import { matchesSearch } from "@/features/players/lib";
import { usePlayers } from "@/features/players/queries";
import { useLanguage } from "@/features/settings/queries";
import type { Player_Serialize as Player, TimeControl } from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { INTL_LOCALE } from "@/lib/language";
import { localStartRating } from "@/lib/timeControl";

export function PlayersPage() {
  const { t } = useTranslation();
  const { data: language = "lt" } = useLanguage();
  const players = usePlayers();
  const [search, setSearch] = useState("");
  const [form, setForm] = useState<{ open: boolean; player: Player | null }>({
    open: false,
    player: null,
  });
  const [toDelete, setToDelete] = useState<Player | null>(null);
  const localRatings = useLocalRatings();
  const [localControl, setLocalControl] = useState<TimeControl>("standard");
  const local = useMemo(() => {
    if (!localRatings.data) return undefined;
    const byPlayer = localRatingByPlayer(localRatings.data, localControl);
    return {
      id: `local-${localControl}`,
      header: t("players.columns.local", {
        timeControl: t(`tournaments.timeControl.${localControl}`),
      }),
      // No local games yet: the FIDE rating it will start from.
      get: (p: Player) => byPlayer.get(p.id) ?? localStartRating(p.details.ratings, localControl),
      startHint: (p: Player) =>
        byPlayer.has(p.id) || localStartRating(p.details.ratings, localControl) === null
          ? null
          : t("players.localStart"),
    };
  }, [localRatings.data, localControl, t]);

  const visible = useMemo(
    () => (players.data ?? []).filter((p) => matchesSearch(p, search)),
    [players.data, search],
  );
  const onEdit = useCallback((player: Player) => setForm({ open: true, player }), []);
  const onDelete = useCallback((player: Player) => setToDelete(player), []);

  return (
    <section className="grid gap-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h1 className="font-semibold text-2xl">{t("players.title")}</h1>
        <div className="flex flex-wrap gap-2">
          <Button variant="outline" asChild>
            <Link to="/local-ratings">
              <ChartLine />
              {t("localRatings.open")}
            </Link>
          </Button>
          <Button onClick={() => setForm({ open: true, player: null })}>
            <Plus />
            {t("players.add")}
          </Button>
        </div>
      </div>

      <FideListPanel locale={INTL_LOCALE[language]} />

      {players.isPending && <p className="text-muted-foreground">{t("app.loading")}</p>}
      {players.isError && (
        <p role="alert" className="text-destructive">
          {errorMessage(t, players.error)}
        </p>
      )}
      {players.data?.length === 0 && <p className="text-muted-foreground">{t("players.empty")}</p>}

      {players.data && players.data.length > 0 && (
        <>
          <div className="flex flex-wrap items-center gap-3">
            <div className="relative w-full max-w-sm">
              <Search
                className="absolute top-2.5 left-2.5 size-4 text-muted-foreground"
                aria-hidden
              />
              <Input
                type="search"
                className="pl-8"
                placeholder={t("players.search")}
                aria-label={t("players.search")}
                value={search}
                onChange={(e) => setSearch(e.target.value)}
              />
            </div>
            <span className="text-muted-foreground text-sm">
              {t("players.count", { count: visible.length })}
            </span>
            <ToggleGroup
              type="single"
              variant="outline"
              size="sm"
              className="ml-auto"
              aria-label={t("players.localColumn")}
              value={localControl}
              onValueChange={(value) => {
                const found = TIME_CONTROLS.find((tc) => tc === value);
                if (found) setLocalControl(found);
              }}
            >
              {TIME_CONTROLS.map((tc) => (
                <ToggleGroupItem key={tc} value={tc} className="px-2.5">
                  {t(`tournaments.timeControl.${tc}`)}
                </ToggleGroupItem>
              ))}
            </ToggleGroup>
          </div>
          {visible.length === 0 ? (
            <p className="text-muted-foreground">{t("players.noMatches")}</p>
          ) : (
            <PlayersTable
              players={visible}
              local={local}
              locale={INTL_LOCALE[language]}
              onEdit={onEdit}
              onDelete={onDelete}
            />
          )}
        </>
      )}

      <PlayerFormDialog
        open={form.open}
        player={form.player}
        onOpenChange={(open) => setForm((f) => ({ ...f, open }))}
      />
      <DeletePlayerDialog player={toDelete} onClose={() => setToDelete(null)} />
    </section>
  );
}
