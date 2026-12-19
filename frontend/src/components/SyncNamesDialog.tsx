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
import type { EntryNameDifference } from "@/lib/bindings";
import { entryRef, useSyncEntryNames } from "@/lib/entryNames";
import { errorMessage } from "@/lib/errors";

type Props = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  differences: readonly EntryNameDifference[];
  /**
   * "player": one renamed player, listed per tournament (asked after a rename).
   * "tournament": one tournament, listed per player (the Sync names button).
   */
  mode: "player" | "tournament";
  /** The renamed player's new name, for the "player" text. */
  name?: string;
};

const keyOf = (d: EntryNameDifference) => `${d.tournament}-${d.player}`;

/**
 * Asks which started or finished tournaments should take the player list's
 * corrected names. Only the name changes; ratings and results stay as they were.
 */
export function SyncNamesDialog({ open, onOpenChange, differences, mode, name }: Props) {
  const { t } = useTranslation();
  const sync = useSyncEntryNames();
  const [chosen, setChosen] = useState<Set<string>>(new Set());

  // Everything ticked each time the dialog opens.
  useEffect(() => {
    if (open) {
      setChosen(new Set(differences.map(keyOf)));
      sync.reset();
    }
  }, [open, differences, sync.reset]);

  const toggle = (k: string) =>
    setChosen((set) => {
      const next = new Set(set);
      if (next.has(k)) next.delete(k);
      else next.add(k);
      return next;
    });

  const confirm = async () => {
    const entries = differences.filter((d) => chosen.has(keyOf(d))).map(entryRef);
    if (entries.length === 0) return onOpenChange(false);
    try {
      await sync.mutateAsync(entries);
      onOpenChange(false);
    } catch {
      // Shown below.
    }
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>
            {mode === "player"
              ? t("syncNames.playerTitle", { count: differences.length })
              : t("syncNames.tournamentTitle")}
          </DialogTitle>
          <DialogDescription>
            {mode === "player"
              ? t("syncNames.playerDescription", { name })
              : t("syncNames.tournamentDescription")}{" "}
            {t("syncNames.onlyName")}
          </DialogDescription>
        </DialogHeader>

        <div className="max-h-80 overflow-y-auto rounded-md border text-sm">
          <table className="w-full">
            <thead className="sticky top-0 bg-background text-muted-foreground">
              <tr>
                <th className="w-8 px-2 py-1.5">
                  <span className="sr-only">{t("syncNames.correct")}</span>
                </th>
                {mode === "player" && (
                  <th className="px-2 py-1.5 text-left font-medium">
                    {t("syncNames.columns.tournament")}
                  </th>
                )}
                <th className="px-2 py-1.5 text-left font-medium">
                  {t("syncNames.columns.inTournament")}
                </th>
                <th className="px-2 py-1.5 text-left font-medium">
                  {t("syncNames.columns.inList")}
                </th>
              </tr>
            </thead>
            <tbody>
              {differences.map((d) => {
                const k = keyOf(d);
                const now = `${d.surname}, ${d.firstName}`;
                return (
                  <tr key={k} className="border-t">
                    <td className="px-2 py-1.5">
                      <input
                        type="checkbox"
                        className="size-4 accent-primary"
                        checked={chosen.has(k)}
                        onChange={() => toggle(k)}
                        aria-label={
                          mode === "player"
                            ? t("syncNames.selectTournament", { tournament: d.tournamentName })
                            : t("syncNames.selectPlayer", { name: now })
                        }
                      />
                    </td>
                    {mode === "player" && (
                      <td className="px-2 py-1.5">
                        {d.tournamentName}{" "}
                        <span className="text-muted-foreground text-xs">
                          ({t(`tournaments.status.${d.status}`)})
                        </span>
                      </td>
                    )}
                    <td className="px-2 py-1.5 text-muted-foreground line-through">
                      {d.entrySurname}, {d.entryFirstName}
                    </td>
                    <td className="px-2 py-1.5 font-medium">{now}</td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>

        {sync.isError && (
          <p role="alert" className="text-destructive text-sm">
            {errorMessage(t, sync.error)}
          </p>
        )}

        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)}>
            {t("syncNames.no")}
          </Button>
          <Button onClick={confirm} disabled={sync.isPending || chosen.size === 0}>
            {t("syncNames.yes", { count: chosen.size })}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
