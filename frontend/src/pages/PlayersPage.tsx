import { Plus, Search } from "lucide-react";
import { useCallback, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { DeletePlayerDialog } from "@/features/players/components/DeletePlayerDialog";
import { FideListPanel } from "@/features/players/components/FideListPanel";
import { PlayerFormDialog } from "@/features/players/components/PlayerFormDialog";
import { PlayersTable } from "@/features/players/components/PlayersTable";
import { matchesSearch } from "@/features/players/lib";
import { usePlayers } from "@/features/players/queries";
import { useLanguage } from "@/features/settings/queries";
import type { Player_Serialize as Player } from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { INTL_LOCALE } from "@/lib/language";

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
        <Button onClick={() => setForm({ open: true, player: null })}>
          <Plus />
          {t("players.add")}
        </Button>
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
          </div>
          {visible.length === 0 ? (
            <p className="text-muted-foreground">{t("players.noMatches")}</p>
          ) : (
            <PlayersTable
              players={visible}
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
