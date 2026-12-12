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
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import type { BoardState_Serialize as BoardState, GameResult, TournamentId } from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { useCorrectResult } from "../queries";
import { NOTATION, RESULTS } from "../results";
import { correctionProblem, MAX_CORRECTION_REASON_LEN } from "../schemas";

type Props = {
  tournament: TournamentId;
  round: number;
  /** The board to correct; `null` closes the dialog. */
  board: BoardState | null;
  onClose: () => void;
};

/** Corrects a result in a closed round, with a reason. */
export function CorrectionDialog({ tournament, round, board, onClose }: Props) {
  return (
    <Dialog open={board !== null} onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="sm:max-w-md">
        {board && (
          <CorrectionForm tournament={tournament} round={round} board={board} onDone={onClose} />
        )}
      </DialogContent>
    </Dialog>
  );
}

function CorrectionForm({
  tournament,
  round,
  board,
  onDone,
}: {
  tournament: TournamentId;
  round: number;
  board: BoardState;
  onDone: () => void;
}) {
  const { t } = useTranslation();
  const correct = useCorrectResult(tournament, round);
  const [corrected, setCorrected] = useState<GameResult | null>(null);
  const [reason, setReason] = useState("");
  const [submitted, setSubmitted] = useState(false);
  const problem = correctionProblem(board.result, corrected, reason);

  const save = () => {
    setSubmitted(true);
    if (problem || !corrected) return;
    correct.mutate({ board: board.board, corrected, reason: reason.trim() }, { onSuccess: onDone });
  };

  return (
    <>
      <DialogHeader>
        <DialogTitle>{t("rounds.correction.title", { board: board.board })}</DialogTitle>
        <DialogDescription>{t("rounds.correction.description")}</DialogDescription>
      </DialogHeader>
      <p className="text-sm">
        {t("rounds.correction.current", { result: board.result ? NOTATION[board.result] : "–" })}
      </p>
      <div className="grid gap-1.5">
        <Label htmlFor="correction-result">{t("rounds.correction.corrected")}</Label>
        <Select
          value={corrected ?? ""}
          onValueChange={(value) => setCorrected(value as GameResult)}
        >
          <SelectTrigger id="correction-result" className="w-full">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {RESULTS.filter((r) => r !== board.result).map((r) => (
              <SelectItem key={r} value={r}>
                {NOTATION[r]} · {t(`rounds.result.${r}`)}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>
      <div className="grid gap-1.5">
        <Label htmlFor="correction-reason">{t("rounds.correction.reason")}</Label>
        <textarea
          id="correction-reason"
          rows={3}
          maxLength={MAX_CORRECTION_REASON_LEN}
          className="rounded-md border border-input bg-transparent px-3 py-2 text-sm shadow-xs outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 dark:bg-input/30"
          placeholder={t("rounds.correction.reasonPlaceholder")}
          value={reason}
          onChange={(e) => setReason(e.target.value)}
        />
      </div>
      {submitted && problem && (
        <p role="alert" className="text-destructive text-sm">
          {t(`errors.${problem}`)}
        </p>
      )}
      {correct.isError && (
        <p role="alert" className="text-destructive text-sm">
          {errorMessage(t, correct.error)}
        </p>
      )}
      <DialogFooter>
        <Button variant="outline" onClick={onDone}>
          {t("common.cancel")}
        </Button>
        <Button disabled={correct.isPending} onClick={save}>
          {t("rounds.correction.save")}
        </Button>
      </DialogFooter>
    </>
  );
}
