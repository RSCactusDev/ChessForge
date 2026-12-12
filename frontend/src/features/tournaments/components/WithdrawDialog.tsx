import { cn } from "cn";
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
import type {
  TournamentId,
  TournamentPlayer_Serialize as TournamentPlayer,
  WithdrawalTreatment,
} from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { displayName } from "@/lib/names";
import { useWithdrawalSuggestion, useWithdrawPlayer } from "../queries";

type Props = {
  tournament: TournamentId;
  /** A Swiss keeps the games played: no annulling. */
  swiss: boolean;
  /** The player withdrawing; `null` closes the dialog. */
  player: TournamentPlayer | null;
  onClose: () => void;
};

const TREATMENTS = ["annul", "forfeitRemaining"] as const satisfies readonly WithdrawalTreatment[];

/** Records a withdrawal. The arbiter chooses the treatment; FIDE's guideline is a hint. */
export function WithdrawDialog({ tournament, swiss, player, onClose }: Props) {
  return (
    <Dialog open={player !== null} onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="sm:max-w-lg">
        {player && (
          <WithdrawForm tournament={tournament} swiss={swiss} player={player} onDone={onClose} />
        )}
      </DialogContent>
    </Dialog>
  );
}

function WithdrawForm({
  tournament,
  swiss,
  player,
  onDone,
}: {
  tournament: TournamentId;
  swiss: boolean;
  player: TournamentPlayer;
  onDone: () => void;
}) {
  const { t } = useTranslation();
  const withdraw = useWithdrawPlayer(tournament);
  const suggestion = useWithdrawalSuggestion(tournament, player.id);
  const [chosen, setChosen] = useState<WithdrawalTreatment | null>(null);
  // Until the arbiter picks one, the FIDE guideline is preselected.
  const treatment = chosen ?? suggestion.data ?? null;
  const name = displayName(player);
  const text = {
    annul: [t("rounds.withdraw.annul"), t("rounds.withdraw.annulHint")],
    forfeitRemaining: [t("rounds.withdraw.forfeit"), t("rounds.withdraw.forfeitHint")],
  } as const;

  return (
    <>
      <DialogHeader>
        <DialogTitle>{t("rounds.withdraw.title", { name })}</DialogTitle>
        <DialogDescription>
          {swiss ? t("rounds.withdraw.descriptionSwiss") : t("rounds.withdraw.description")}
        </DialogDescription>
      </DialogHeader>
      <fieldset className="grid gap-2">
        {(swiss ? (["forfeitRemaining"] as const) : TREATMENTS).map((option) => (
          <label
            key={option}
            className={cn(
              "flex cursor-pointer gap-3 rounded-md border p-3 text-sm hover:bg-accent",
              treatment === option && "border-primary",
            )}
          >
            <input
              type="radio"
              name="treatment"
              className="mt-0.5 size-4 accent-primary"
              checked={treatment === option}
              onChange={() => setChosen(option)}
            />
            <span className="grid gap-1">
              <span className="font-medium">
                {text[option][0]}
                {suggestion.data === option && (
                  <span className="ml-2 rounded-full bg-secondary px-2 py-0.5 font-normal text-secondary-foreground text-xs">
                    {t("rounds.withdraw.suggested")}
                  </span>
                )}
              </span>
              <span className="text-muted-foreground">{text[option][1]}</span>
            </span>
          </label>
        ))}
      </fieldset>
      {withdraw.isError && (
        <p role="alert" className="text-destructive text-sm">
          {errorMessage(t, withdraw.error)}
        </p>
      )}
      <DialogFooter>
        <Button variant="outline" onClick={onDone}>
          {t("common.cancel")}
        </Button>
        <Button
          variant="destructive"
          disabled={treatment === null || withdraw.isPending}
          onClick={() =>
            treatment && withdraw.mutate({ player: player.id, treatment }, { onSuccess: onDone })
          }
        >
          {t("rounds.withdraw.confirm")}
        </Button>
      </DialogFooter>
    </>
  );
}
