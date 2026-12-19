import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useNavigate } from "react-router";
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
import { Label } from "@/components/ui/label";
import type {
  TournamentId,
  TournamentSummary_Serialize as TournamentSummary,
} from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { suggestGroups } from "../groups";
import { useJoinTournaments } from "../queries";

type Props = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** Tournaments not yet in a tournament with groups, newest first. */
  tournaments: TournamentSummary[];
};

/**
 * Joins tournaments into one tournament with groups. Only names change: each
 * keeps its players, rounds and results.
 */
export function JoinTournamentsDialog({ open, onOpenChange, tournaments }: Props) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const join = useJoinTournaments();
  const [chosen, setChosen] = useState<TournamentId[]>([]);
  const [name, setName] = useState("");
  const [groupNames, setGroupNames] = useState<Record<number, string>>({});

  useEffect(() => {
    if (open) {
      setChosen([]);
      setName("");
      setGroupNames({});
      join.reset();
    }
  }, [open, join.reset]);

  // Chosen in list order; the names are suggested afresh when the choice changes.
  const picked = tournaments.filter((t) => chosen.includes(t.id));
  const toggle = (id: TournamentId) => {
    const next = chosen.includes(id) ? chosen.filter((c) => c !== id) : [...chosen, id];
    setChosen(next);
    const list = tournaments.filter((t) => next.includes(t.id));
    const suggestion = suggestGroups(list.map((t) => t.name));
    setName(suggestion.event);
    setGroupNames(Object.fromEntries(list.map((t, i) => [t.id, suggestion.groups[i] ?? t.name])));
  };

  const confirm = async () => {
    try {
      const event = await join.mutateAsync({
        name,
        groups: picked.map((t) => ({ tournament: t.id, name: groupNames[t.id] ?? "" })),
      });
      onOpenChange(false);
      const first = event.groups[0];
      if (first) navigate(`/tournaments/${first.tournament}`);
    } catch {
      // Shown below.
    }
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>{t("groups.join.title")}</DialogTitle>
          <DialogDescription>{t("groups.join.description")}</DialogDescription>
        </DialogHeader>

        <div className="grid gap-1.5">
          <Label>{t("groups.join.choose")}</Label>
          <div className="max-h-56 overflow-y-auto rounded-md border text-sm">
            {tournaments.map((tournament) => (
              <label
                key={tournament.id}
                className="flex cursor-pointer items-center gap-2 border-t px-3 py-1.5 first:border-t-0"
              >
                <input
                  type="checkbox"
                  className="size-4 accent-primary"
                  checked={chosen.includes(tournament.id)}
                  onChange={() => toggle(tournament.id)}
                />
                <span>{tournament.name}</span>
                <span className="ml-auto text-muted-foreground text-xs">
                  {t(`tournaments.status.${tournament.status}`)}
                </span>
              </label>
            ))}
          </div>
        </div>

        {picked.length > 0 && (
          <div className="grid gap-3">
            <div className="grid gap-1.5">
              <Label htmlFor="join-name">{t("groups.name")}</Label>
              <Input id="join-name" value={name} onChange={(e) => setName(e.target.value)} />
            </div>
            <div className="grid gap-2">
              <Label>{t("groups.groupNames")}</Label>
              {picked.map((tournament) => (
                <div key={tournament.id} className="grid gap-1">
                  <Input
                    aria-label={t("groups.groupNameFor", { name: tournament.name })}
                    value={groupNames[tournament.id] ?? ""}
                    onChange={(e) =>
                      setGroupNames((g) => ({ ...g, [tournament.id]: e.target.value }))
                    }
                  />
                  <span className="text-muted-foreground text-xs">{tournament.name}</span>
                </div>
              ))}
            </div>
            <p className="text-muted-foreground text-sm">{t("groups.join.unchanged")}</p>
          </div>
        )}

        {join.isError && (
          <p role="alert" className="text-destructive text-sm">
            {errorMessage(t, join.error)}
          </p>
        )}

        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)}>
            {t("common.cancel")}
          </Button>
          <Button onClick={confirm} disabled={join.isPending || picked.length < 2}>
            {t("groups.join.confirm")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
