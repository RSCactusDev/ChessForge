import { cn } from "cn";
import { Swords } from "lucide-react";
import { useState } from "react";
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
import type {
  AbsenceKind,
  TournamentDetails_Serialize as Tournament,
  TournamentPlayer_Serialize as TournamentPlayer,
} from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { displayName } from "@/lib/names";
import { usePairNextRound } from "../queries";
import { absencesOf, drawLot, halfByeBlocked, isSwiss, playersToPair } from "../swiss";

type Props = {
  tournament: Tournament;
  /** The round to pair (the tournament's next round). */
  round: number;
  className?: string;
};

/**
 * Pairs round `round` and opens it. A round-robin is paired at once; a Swiss first
 * asks which players are left out (½-point bye or absent).
 */
export function PairRoundButton({ tournament, round, className }: Props) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const pair = usePairNextRound(tournament.id);
  const [asking, setAsking] = useState(false);
  const swiss = isSwiss(tournament);

  const run = (choices: ReadonlyMap<number, AbsenceKind>) =>
    pair.mutate(
      { absences: absencesOf(choices), lot: drawLot() },
      {
        onSuccess: (saved) => {
          setAsking(false);
          navigate(`/tournaments/${saved.id}/rounds/${round}`);
        },
      },
    );

  return (
    <div className={cn("grid gap-2", className)}>
      <Button
        className="w-fit"
        disabled={pair.isPending}
        onClick={() => {
          pair.reset();
          if (swiss) setAsking(true);
          else run(new Map());
        }}
      >
        <Swords />
        {t("rounds.pair", { number: round })}
      </Button>
      {pair.isError && !asking && (
        <p role="alert" className="text-destructive text-sm">
          {errorMessage(t, pair.error)}
        </p>
      )}
      {swiss && (
        <Dialog open={asking} onOpenChange={setAsking}>
          <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-2xl">
            {asking && (
              <ByesForm
                tournament={tournament}
                round={round}
                pending={pair.isPending}
                error={pair.isError ? errorMessage(t, pair.error) : null}
                onCancel={() => setAsking(false)}
                onPair={run}
              />
            )}
          </DialogContent>
        </Dialog>
      )}
    </div>
  );
}

type Choice = "plays" | AbsenceKind;
const CHOICES = ["plays", "halfPointBye", "zeroPointBye"] as const satisfies readonly Choice[];

function ByesForm({
  tournament,
  round,
  pending,
  error,
  onCancel,
  onPair,
}: {
  tournament: Tournament;
  round: number;
  pending: boolean;
  error: string | null;
  onCancel: () => void;
  onPair: (choices: ReadonlyMap<number, AbsenceKind>) => void;
}) {
  const { t } = useTranslation();
  const [choices, setChoices] = useState<ReadonlyMap<number, AbsenceKind>>(new Map());
  const players = playersToPair(tournament, round);
  const out = choices.size;
  const toPair = players.length - out;
  const firstColor = tournament.settings.swiss.firstColor;

  const choose = (player: TournamentPlayer, choice: Choice) =>
    setChoices((current) => {
      const next = new Map(current);
      if (choice === "plays") next.delete(player.id);
      else next.set(player.id, choice);
      return next;
    });

  return (
    <>
      <DialogHeader>
        <DialogTitle>{t("rounds.byes.title", { number: round })}</DialogTitle>
        <DialogDescription>{t("rounds.byes.description")}</DialogDescription>
      </DialogHeader>
      <ul className="grid gap-1" aria-label={t("rounds.byes.players")}>
        {players.map((player) => {
          const current: Choice = choices.get(player.id) ?? "plays";
          const blocked = halfByeBlocked(tournament, round, player.id);
          return (
            <li
              key={player.id}
              className="flex flex-wrap items-center justify-between gap-2 rounded-md px-2 py-1 hover:bg-accent/50"
            >
              <span className="text-sm">
                <span className="mr-2 inline-block w-8 text-right text-muted-foreground tabular-nums">
                  {player.startNumber}.
                </span>
                {displayName(player)}
              </span>
              <fieldset className="flex items-center gap-1">
                <legend className="sr-only">{displayName(player)}</legend>
                {CHOICES.map((choice) => {
                  const disabled =
                    choice === "halfPointBye" && blocked !== null && current !== choice;
                  return (
                    <Button
                      key={choice}
                      type="button"
                      size="sm"
                      variant={current === choice ? "default" : "outline"}
                      aria-pressed={current === choice}
                      disabled={disabled}
                      title={disabled && blocked ? t(`rounds.byes.blocked.${blocked}`) : undefined}
                      onClick={() => choose(player, choice)}
                    >
                      {t(`rounds.byes.choice.${choice}`)}
                    </Button>
                  );
                })}
              </fieldset>
            </li>
          );
        })}
      </ul>
      <p className="text-muted-foreground text-sm" aria-live="polite">
        {t("rounds.byes.summary", { count: toPair })}
        {toPair % 2 === 1 && ` ${t("rounds.byes.pairingBye")}`}
      </p>
      {round === 1 && (
        <p className="text-muted-foreground text-sm">{t(`rounds.byes.firstColor.${firstColor}`)}</p>
      )}
      {error && (
        <p role="alert" className="text-destructive text-sm">
          {error}
        </p>
      )}
      <DialogFooter>
        <Button type="button" variant="outline" onClick={onCancel}>
          {t("common.cancel")}
        </Button>
        <Button type="button" disabled={pending || toPair < 2} onClick={() => onPair(choices)}>
          <Swords />
          {t("rounds.pair", { number: round })}
        </Button>
      </DialogFooter>
    </>
  );
}
