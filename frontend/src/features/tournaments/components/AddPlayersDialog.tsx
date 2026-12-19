import { Search, UserPlus } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import type {
  Player_Serialize as Player,
  PlayerId,
  TimeControl,
  TournamentDetails_Serialize as Tournament,
} from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { compareNames, displayName, matchesWords } from "@/lib/names";
import { ratingIn } from "@/lib/timeControl";
import { useAddPlayers } from "../queries";

type Props = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  tournament: Tournament;
  /** The shared player list (the page loads it). */
  players: Player[];
  /** Opens the new-player form (the page owns it). */
  onNewPlayer?: () => void;
  /** A player just created from here: ticked, ready to add. */
  created?: PlayerId | null;
};

/** Picks players from the shared list, several at once. */
export function AddPlayersDialog({
  open,
  onOpenChange,
  tournament,
  players,
  onNewPlayer,
  created = null,
}: Props) {
  const { t } = useTranslation();
  const add = useAddPlayers(tournament.id);
  const [search, setSearch] = useState("");
  const [selected, setSelected] = useState<Set<PlayerId>>(new Set());
  const timeControl: TimeControl = tournament.settings.timeControl;

  useEffect(() => {
    if (open) {
      setSearch("");
      setSelected(new Set());
      add.reset();
    }
  }, [open, add.reset]);

  useEffect(() => {
    if (created !== null) {
      setSelected((current) => new Set(current).add(created));
      setSearch("");
    }
  }, [created]);

  const available = useMemo(() => {
    const entered = new Set(tournament.players.map((p) => p.playerId));
    return players
      .filter((p) => !entered.has(p.id))
      .sort((a, b) => compareNames(a.details, b.details));
  }, [players, tournament.players]);
  const visible = available.filter(({ details: d }) =>
    matchesWords([d.surname, d.firstName, d.fideId, d.city, d.club], search),
  );

  const toggle = (id: PlayerId) =>
    setSelected((current) => {
      const next = new Set(current);
      if (!next.delete(id)) next.add(id);
      return next;
    });

  const emptyMessage =
    players.length === 0
      ? t("tournaments.picker.noPlayers")
      : available.length === 0
        ? t("tournaments.picker.allEntered")
        : visible.length === 0
          ? t("tournaments.picker.noMatches")
          : null;

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-xl">
        <DialogHeader>
          <DialogTitle>{t("tournaments.picker.title")}</DialogTitle>
          <DialogDescription>{t("tournaments.picker.description")}</DialogDescription>
        </DialogHeader>

        {onNewPlayer && (
          <Button variant="outline" className="w-fit" onClick={onNewPlayer}>
            <UserPlus />
            {t("tournaments.picker.newPlayer")}
          </Button>
        )}

        <div className="relative">
          <Search className="absolute top-2.5 left-2.5 size-4 text-muted-foreground" aria-hidden />
          <Input
            type="search"
            className="pl-8"
            autoFocus
            placeholder={t("tournaments.picker.search")}
            aria-label={t("tournaments.picker.search")}
            value={search}
            onChange={(e) => setSearch(e.target.value)}
          />
        </div>

        {emptyMessage ? (
          <p className="py-6 text-center text-muted-foreground text-sm">{emptyMessage}</p>
        ) : (
          <ul className="grid max-h-80 gap-0.5 overflow-y-auto">
            {visible.map((p) => {
              // Checkers is rated locally: the chess rating would mislead here.
              const rating =
                timeControl === "checkers" ? null : ratingIn(p.details.ratings, timeControl);
              return (
                <li key={p.id}>
                  <label className="flex cursor-pointer items-center gap-3 rounded-md px-2 py-1.5 text-sm hover:bg-accent">
                    <input
                      type="checkbox"
                      className="size-4 accent-primary"
                      checked={selected.has(p.id)}
                      onChange={() => toggle(p.id)}
                      aria-label={t("tournaments.picker.select", { name: displayName(p.details) })}
                    />
                    <span className="flex-1">
                      {timeControl !== "checkers" && p.details.title && (
                        <span className="mr-1.5 text-muted-foreground">{p.details.title}</span>
                      )}
                      {displayName(p.details)}
                    </span>
                    <span className="text-muted-foreground tabular-nums">{rating}</span>
                    <span className="w-40 truncate text-muted-foreground">
                      {[p.details.city, p.details.club].filter(Boolean).join(" · ")}
                    </span>
                  </label>
                </li>
              );
            })}
          </ul>
        )}

        {add.isError && (
          <p role="alert" className="text-destructive text-sm">
            {errorMessage(t, add.error)}
          </p>
        )}
        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)}>
            {t("common.cancel")}
          </Button>
          <Button
            disabled={selected.size === 0 || add.isPending}
            onClick={() => add.mutate([...selected], { onSuccess: () => onOpenChange(false) })}
          >
            {t("tournaments.picker.add", { count: selected.size })}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
