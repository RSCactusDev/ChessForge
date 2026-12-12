import { useState } from "react";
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
import type { TournamentId } from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { matchesWords } from "@/lib/names";
import { useAddStage } from "../queries";

/** A tournament that can be added, as the page provides it. */
export type StageChoice = { id: TournamentId; name: string; detail: string };

type Props = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  marathonId: number;
  /** Tournaments not yet in the marathon. */
  choices: StageChoice[];
};

/** Picks existing tournaments to add as stages, in the order ticked. */
export function AddStageDialog({ open, onOpenChange, marathonId, choices }: Props) {
  const { t } = useTranslation();
  const add = useAddStage(marathonId);
  const [search, setSearch] = useState("");
  const [chosen, setChosen] = useState<TournamentId[]>([]);
  const shown = choices.filter((c) => matchesWords([c.name, c.detail], search));

  const toggle = (id: TournamentId) =>
    setChosen((list) => (list.includes(id) ? list.filter((x) => x !== id) : [...list, id]));

  const onAdd = async () => {
    for (const id of chosen) {
      await add.mutateAsync(id);
    }
    setChosen([]);
    onOpenChange(false);
  };

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => {
        if (next) {
          setChosen([]);
          setSearch("");
          add.reset();
        }
        onOpenChange(next);
      }}
    >
      <DialogContent className="sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>{t("marathons.addStage.title")}</DialogTitle>
          <DialogDescription>{t("marathons.addStage.description")}</DialogDescription>
        </DialogHeader>
        {choices.length === 0 ? (
          <p className="text-muted-foreground text-sm">{t("marathons.addStage.none")}</p>
        ) : (
          <div className="grid gap-2">
            <Input
              type="search"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder={t("marathons.addStage.search")}
              aria-label={t("marathons.addStage.search")}
            />
            <ul className="max-h-72 overflow-y-auto rounded-md border p-1">
              {shown.map((c) => (
                <li key={c.id}>
                  <label className="flex cursor-pointer items-center gap-3 rounded-md px-2 py-1.5 text-sm hover:bg-accent">
                    <input
                      type="checkbox"
                      className="size-4 accent-primary"
                      checked={chosen.includes(c.id)}
                      onChange={() => toggle(c.id)}
                    />
                    <span className="flex-1">{c.name}</span>
                    <span className="text-muted-foreground text-xs">{c.detail}</span>
                  </label>
                </li>
              ))}
            </ul>
          </div>
        )}
        {add.isError && (
          <p role="alert" className="text-destructive text-sm">
            {errorMessage(t, add.error)}
          </p>
        )}
        <DialogFooter>
          <Button type="button" variant="outline" onClick={() => onOpenChange(false)}>
            {t("common.cancel")}
          </Button>
          <Button type="button" disabled={chosen.length === 0 || add.isPending} onClick={onAdd}>
            {t("marathons.addStage.add", { count: chosen.length })}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
