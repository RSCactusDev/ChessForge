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
import type { TournamentDetails_Serialize as Tournament } from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { displayName } from "@/lib/names";
import { invalidStartNumbers, orderedPlayers } from "../lib";
import { useAssignStartNumbers } from "../queries";

type Props = { open: boolean; onOpenChange: (open: boolean) => void; tournament: Tournament };

/** Start numbers typed by the arbiter, e.g. after drawing lots at the venue. */
export function ManualNumbersDialog({ open, onOpenChange, tournament }: Props) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-md">
        {/* Mounted on each open, so it starts from the saved numbers. */}
        <ManualNumbersForm tournament={tournament} onDone={() => onOpenChange(false)} />
      </DialogContent>
    </Dialog>
  );
}

function ManualNumbersForm({ tournament, onDone }: { tournament: Tournament; onDone: () => void }) {
  const { t } = useTranslation();
  const assign = useAssignStartNumbers(tournament.id);
  const players = orderedPlayers(tournament.players);
  const count = players.length;
  const [numbers, setNumbers] = useState<Map<number, string>>(
    () => new Map(players.map((p) => [p.id, p.startNumber?.toString() ?? ""])),
  );
  const [submitted, setSubmitted] = useState(false);

  const bad = invalidStartNumbers(numbers);
  const save = () => {
    setSubmitted(true);
    if (bad.size > 0) return;
    assign.mutate(
      {
        method: "manual",
        numbers: [...numbers].map(([id, text]) => ({ id, startNumber: Number(text.trim()) })),
      },
      { onSuccess: onDone },
    );
  };

  return (
    <>
      <DialogHeader>
        <DialogTitle>{t("tournaments.seeding.manual")}</DialogTitle>
        <DialogDescription>{t("tournaments.seeding.manualHint", { count })}</DialogDescription>
      </DialogHeader>
      <ul className="grid max-h-96 gap-1.5 overflow-y-auto pr-1">
        {players.map((p) => (
          <li key={p.id} className="flex items-center gap-3">
            <Input
              className="w-16 text-right tabular-nums"
              inputMode="numeric"
              autoComplete="off"
              aria-label={t("tournaments.seeding.numberFor", { name: displayName(p) })}
              aria-invalid={submitted && bad.has(p.id) ? true : undefined}
              value={numbers.get(p.id) ?? ""}
              onChange={(e) => {
                const value = e.target.value;
                setNumbers((current) => new Map(current).set(p.id, value));
              }}
            />
            <span className="text-sm">{displayName(p)}</span>
          </li>
        ))}
      </ul>
      {submitted && bad.size > 0 && (
        <p role="alert" className="text-destructive text-sm">
          {t("tournaments.seeding.invalidNumbers", { count })}
        </p>
      )}
      {assign.isError && (
        <p role="alert" className="text-destructive text-sm">
          {errorMessage(t, assign.error)}
        </p>
      )}
      <DialogFooter>
        <Button variant="outline" onClick={onDone}>
          {t("tournaments.seeding.cancelManual")}
        </Button>
        <Button disabled={assign.isPending} onClick={save}>
          {t("tournaments.seeding.saveManual")}
        </Button>
      </DialogFooter>
    </>
  );
}
