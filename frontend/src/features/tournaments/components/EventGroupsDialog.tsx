import { ChevronDown, ChevronUp, LogOut, Plus, Trash2 } from "lucide-react";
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
import type { Event, EventGroup, TournamentId } from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import {
  useAddEventGroup,
  useDeleteTournament,
  useRemoveEventGroup,
  useSeparateEvent,
  useUpdateEvent,
} from "../queries";

/** A group being taken out or deleted, waiting for confirmation (delete: two steps). */
type Pending = { kind: "out" | "delete"; group: EventGroup; step: 1 | 2 };

type Props = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  event: Event;
  /** The group being viewed: a new group copies its settings. */
  current: TournamentId;
};

/** Renames and reorders the groups, adds a group, or separates them again. */
export function EventGroupsDialog({ open, onOpenChange, event, current }: Props) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const update = useUpdateEvent();
  const add = useAddEventGroup();
  const separate = useSeparateEvent();
  const takeOut = useRemoveEventGroup();
  const remove = useDeleteTournament();
  const [pending, setPending] = useState<Pending | null>(null);
  const [name, setName] = useState(event.name);
  const [groups, setGroups] = useState<EventGroup[]>(event.groups);
  const [newGroup, setNewGroup] = useState("");
  const [separating, setSeparating] = useState(false);

  useEffect(() => {
    if (open) {
      setName(event.name);
      setGroups(event.groups);
      setNewGroup("");
      setSeparating(false);
      setPending(null);
      update.reset();
      add.reset();
      separate.reset();
      takeOut.reset();
      remove.reset();
    }
  }, [open, event, update.reset, add.reset, separate.reset, takeOut.reset, remove.reset]);

  // After the group being viewed is deleted, show another group (or the list).
  const leave = (gone: TournamentId) => {
    if (gone !== current) return;
    const other = event.groups.find((g) => g.tournament !== gone);
    navigate(other ? `/tournaments/${other.tournament}` : "/tournaments");
  };
  const confirmPending = (p: Pending) =>
    run(async () => {
      if (p.kind === "out") {
        await takeOut.mutateAsync({ id: event.id, tournament: p.group.tournament });
      } else if (p.step === 1) {
        setPending({ ...p, step: 2 });
        return;
      } else {
        await remove.mutateAsync({ id: p.group.tournament, confirmedStarted: true });
        leave(p.group.tournament);
      }
      onOpenChange(false);
    });

  const move = (i: number, by: number) =>
    setGroups((gs) => {
      const next = [...gs];
      const [g] = next.splice(i, 1);
      if (g) next.splice(i + by, 0, g);
      return next;
    });
  const rename = (i: number, value: string) =>
    setGroups((gs) => gs.map((g, j) => (j === i ? { ...g, name: value } : g)));

  const run = async (action: () => Promise<unknown>) => {
    try {
      await action();
    } catch {
      // Shown below.
    }
  };
  const error = update.error ?? add.error ?? separate.error ?? takeOut.error ?? remove.error;

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-xl">
        <DialogHeader>
          <DialogTitle>{t("groups.edit.title")}</DialogTitle>
          <DialogDescription>{t("groups.edit.description")}</DialogDescription>
        </DialogHeader>

        <div className="grid gap-1.5">
          <Label htmlFor="event-name">{t("groups.name")}</Label>
          <Input id="event-name" value={name} onChange={(e) => setName(e.target.value)} />
        </div>

        <div className="grid gap-2">
          <Label>{t("groups.groupNames")}</Label>
          {groups.map((g, i) => (
            <div key={g.tournament} className="flex items-center gap-1">
              <Input
                aria-label={t("groups.groupName", { number: i + 1 })}
                value={g.name}
                onChange={(e) => rename(i, e.target.value)}
              />
              <Button
                variant="ghost"
                size="icon"
                aria-label={t("groups.edit.up")}
                disabled={i === 0}
                onClick={() => move(i, -1)}
              >
                <ChevronUp />
              </Button>
              <Button
                variant="ghost"
                size="icon"
                aria-label={t("groups.edit.down")}
                disabled={i === groups.length - 1}
                onClick={() => move(i, 1)}
              >
                <ChevronDown />
              </Button>
              <Button
                variant="ghost"
                size="icon"
                aria-label={t("groups.edit.takeOut", { name: g.name })}
                title={t("groups.edit.takeOut", { name: g.name })}
                onClick={() => setPending({ kind: "out", group: g, step: 1 })}
              >
                <LogOut />
              </Button>
              <Button
                variant="ghost"
                size="icon"
                className="text-destructive hover:text-destructive"
                aria-label={t("groups.edit.delete", { name: g.name })}
                title={t("groups.edit.delete", { name: g.name })}
                onClick={() => setPending({ kind: "delete", group: g, step: 1 })}
              >
                <Trash2 />
              </Button>
            </div>
          ))}
        </div>

        {pending && (
          <div className="grid gap-2 rounded-md border border-destructive/50 p-3 text-sm">
            <p className={pending.step === 2 ? "font-medium" : undefined}>
              {pending.kind === "out"
                ? t("groups.edit.takeOutConfirm", { name: pending.group.name })
                : pending.step === 1
                  ? t("groups.edit.deleteConfirm", { name: pending.group.name })
                  : t("groups.edit.deleteSure", { name: pending.group.name })}
            </p>
            {event.groups.length === 2 && (
              <p className="text-muted-foreground">{t("groups.edit.lastGroup")}</p>
            )}
            <div className="flex gap-2">
              <Button
                variant={pending.kind === "delete" ? "destructive" : "default"}
                disabled={takeOut.isPending || remove.isPending}
                onClick={() => confirmPending(pending)}
              >
                {pending.kind === "out"
                  ? t("groups.edit.takeOutYes")
                  : pending.step === 1
                    ? t("groups.edit.deleteNext")
                    : t("groups.edit.deleteYes")}
              </Button>
              <Button variant="outline" onClick={() => setPending(null)}>
                {t("syncNames.no")}
              </Button>
            </div>
          </div>
        )}

        <div className="grid gap-1.5">
          <Label htmlFor="new-group">{t("groups.edit.add")}</Label>
          <div className="flex gap-2">
            <Input
              id="new-group"
              value={newGroup}
              placeholder={t("groups.edit.addPlaceholder")}
              onChange={(e) => setNewGroup(e.target.value)}
            />
            <Button
              variant="outline"
              disabled={add.isPending || newGroup.trim() === ""}
              onClick={() =>
                run(async () => {
                  const created = await add.mutateAsync({
                    id: event.id,
                    name: newGroup,
                    like: current,
                  });
                  onOpenChange(false);
                  navigate(`/tournaments/${created}`);
                })
              }
            >
              <Plus />
              {t("groups.edit.addButton")}
            </Button>
          </div>
          <p className="text-muted-foreground text-xs">{t("groups.edit.addHint")}</p>
        </div>

        {separating && (
          <div className="grid gap-2 rounded-md border border-destructive/50 p-3 text-sm">
            <p>{t("groups.edit.separateConfirm")}</p>
            <div className="flex gap-2">
              <Button
                variant="destructive"
                disabled={separate.isPending}
                onClick={() =>
                  run(async () => {
                    await separate.mutateAsync(event.id);
                    onOpenChange(false);
                  })
                }
              >
                {t("groups.edit.separateYes")}
              </Button>
              <Button variant="outline" onClick={() => setSeparating(false)}>
                {t("syncNames.no")}
              </Button>
            </div>
          </div>
        )}

        {error && (
          <p role="alert" className="text-destructive text-sm">
            {errorMessage(t, error)}
          </p>
        )}

        <DialogFooter className="sm:justify-between">
          <Button variant="outline" onClick={() => setSeparating(true)} disabled={separating}>
            {t("groups.edit.separate")}
          </Button>
          <div className="flex gap-2">
            <Button variant="outline" onClick={() => onOpenChange(false)}>
              {t("common.cancel")}
            </Button>
            <Button
              disabled={update.isPending}
              onClick={() =>
                run(async () => {
                  await update.mutateAsync({ id: event.id, name, groups });
                  onOpenChange(false);
                })
              }
            >
              {t("common.save")}
            </Button>
          </div>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
