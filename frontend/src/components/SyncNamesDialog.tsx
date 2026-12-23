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
import type { EntryNameDifference, Sex } from "@/lib/bindings";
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

/** A name with the city, club, birth year and sex below, as a tournament or the player list has them. */
function Identity({
  surname,
  firstName,
  city,
  club,
  birthYear,
  sex,
  old,
}: {
  surname: string;
  firstName: string;
  city?: string | null;
  club?: string | null;
  birthYear?: number | null;
  sex?: Sex | null;
  old?: boolean;
}) {
  const { t } = useTranslation();
  const details = [city, club, birthYear, sex && t(`players.sex.${sex}`)]
    .filter(Boolean)
    .join(" · ");
  return (
    <div className={old ? "text-muted-foreground line-through" : undefined}>
      <div className={old ? undefined : "font-medium"}>
        {surname}, {firstName}
      </div>
      <div className="text-muted-foreground text-xs">{details || "—"}</div>
    </div>
  );
}

/**
 * Asks which started or finished tournaments should take the player list's
 * corrected details. Ratings and results stay as they were.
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
                    <td className="px-2 py-1.5">
                      <Identity
                        surname={d.entrySurname}
                        firstName={d.entryFirstName}
                        city={d.entryCity}
                        club={d.entryClub}
                        birthYear={d.entryBirthYear}
                        sex={d.entrySex}
                        old
                      />
                    </td>
                    <td className="px-2 py-1.5">
                      <Identity
                        surname={d.surname}
                        firstName={d.firstName}
                        city={d.city}
                        club={d.club}
                        birthYear={d.birthYear}
                        sex={d.sex}
                      />
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>

        {differences.some((d) => chosen.has(keyOf(d)) && d.birthYear !== d.entryBirthYear) && (
          <p className="text-muted-foreground text-sm">{t("syncNames.birthYearWarning")}</p>
        )}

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
