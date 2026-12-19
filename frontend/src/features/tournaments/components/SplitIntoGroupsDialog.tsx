import { useEffect, useState } from "react";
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
import { Label } from "@/components/ui/label";
import type { TournamentId } from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { useSplitIntoGroups } from "../queries";

type Props = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  tournament: TournamentId;
  name: string;
};

/**
 * Makes an ordinary tournament the first group of a tournament with groups, with an
 * empty second group set up like it. Nothing in it changes but its name.
 */
export function SplitIntoGroupsDialog({ open, onOpenChange, tournament, name }: Props) {
  const { t } = useTranslation();
  const split = useSplitIntoGroups();
  const [eventName, setEventName] = useState(name);
  const [thisGroup, setThisGroup] = useState("");
  const [newGroup, setNewGroup] = useState("");

  useEffect(() => {
    if (open) {
      setEventName(name);
      setThisGroup("");
      setNewGroup("");
      split.reset();
    }
  }, [open, name, split.reset]);

  const ready = eventName.trim() !== "" && thisGroup.trim() !== "" && newGroup.trim() !== "";

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-lg">
        <form
          className="grid gap-4"
          onSubmit={(e) => {
            e.preventDefault();
            if (!ready) return;
            split.mutate(
              { name: eventName, tournament, thisGroup, newGroup },
              { onSuccess: () => onOpenChange(false) },
            );
          }}
        >
          <DialogHeader>
            <DialogTitle>{t("groups.split.title")}</DialogTitle>
            <DialogDescription>{t("groups.split.description")}</DialogDescription>
          </DialogHeader>
          <div className="grid gap-1.5">
            <Label htmlFor="split-name">{t("groups.name")}</Label>
            <Input
              id="split-name"
              autoComplete="off"
              value={eventName}
              onChange={(e) => setEventName(e.target.value)}
            />
          </div>
          <div className="grid gap-1.5">
            <Label htmlFor="split-this">{t("groups.split.thisGroup")}</Label>
            <Input
              id="split-this"
              autoComplete="off"
              autoFocus
              placeholder={t("groups.split.thisPlaceholder")}
              value={thisGroup}
              onChange={(e) => setThisGroup(e.target.value)}
            />
            <p className="text-muted-foreground text-sm">{t("groups.split.thisHint")}</p>
          </div>
          <div className="grid gap-1.5">
            <Label htmlFor="split-new">{t("groups.split.newGroup")}</Label>
            <Input
              id="split-new"
              autoComplete="off"
              placeholder={t("groups.edit.addPlaceholder")}
              value={newGroup}
              onChange={(e) => setNewGroup(e.target.value)}
            />
            <p className="text-muted-foreground text-sm">{t("groups.edit.addHint")}</p>
          </div>
          {split.error && (
            <p role="alert" className="text-destructive text-sm">
              {errorMessage(t, split.error)}
            </p>
          )}
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => onOpenChange(false)}>
              {t("common.cancel")}
            </Button>
            <Button type="submit" disabled={!ready || split.isPending}>
              {t("groups.split.confirm")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
