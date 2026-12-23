import { Dices } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { CastlingGuide } from "@/components/CastlingGuide";
import { MiniBoard, pieceLetters } from "@/components/MiniBoard";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import type { StartPositionBoard } from "@/lib/bindings";
import { drawStartPosition, isStartPosition, MAX_START_POSITION } from "@/lib/chessPieces";
import { errorMessage } from "@/lib/errors";
import { useSetStartPosition } from "../queries";
import { CastlingButton } from "./CastlingButton";

type Props = {
  tournament: number;
  round: number;
  position: StartPositionBoard;
  /** It can still be redrawn or typed: no result entered yet. */
  editable: boolean;
};

/** A Chess960 round's starting position on a small board. */
export function RoundStartPosition({ tournament, round, position, editable }: Props) {
  const { t } = useTranslation();
  const change = useSetStartPosition(tournament, round);
  const [typed, setTyped] = useState("");
  const number = typed.trim() === "" ? Number.NaN : Number(typed);
  const invalid = typed.trim() !== "" && !isStartPosition(number);
  const [castling, setCastling] = useState(false);
  const save = (n: number) => change.mutate(n, { onSuccess: () => setTyped("") });

  return (
    <section
      className="flex flex-wrap items-start gap-4 rounded-md border p-4"
      aria-labelledby="start-position-title"
    >
      <MiniBoard position={position} />
      <div className="grid gap-2">
        <h2 id="start-position-title" className="font-semibold">
          {t("chess960.position", { number: position.number })}
        </h2>
        <p className="tracking-widest">{pieceLetters(position.backRank, t)}</p>
        {editable && (
          <>
            <form
              className="flex flex-wrap items-center gap-2"
              onSubmit={(e) => {
                e.preventDefault();
                if (isStartPosition(number)) save(number);
              }}
            >
              <Button
                type="button"
                variant="outline"
                disabled={change.isPending}
                onClick={() => save(drawStartPosition())}
              >
                <Dices />
                {t("chess960.draw")}
              </Button>
              <Input
                type="number"
                inputMode="numeric"
                min={0}
                max={MAX_START_POSITION}
                className="w-24"
                placeholder={`0–${MAX_START_POSITION}`}
                aria-label={t("chess960.number")}
                aria-invalid={invalid ? true : undefined}
                value={typed}
                onChange={(e) => setTyped(e.target.value)}
              />
              <Button
                type="submit"
                variant="outline"
                disabled={change.isPending || !isStartPosition(number)}
              >
                {t("chess960.set")}
              </Button>
            </form>
            {invalid && <p className="text-destructive text-sm">{t("chess960.numberRange")}</p>}
            <p className="text-muted-foreground text-sm">{t("chess960.editableHint")}</p>
          </>
        )}
        {change.isError && (
          <p role="alert" className="text-destructive text-sm">
            {errorMessage(t, change.error)}
          </p>
        )}
        <CastlingButton open={castling} onToggle={() => setCastling(!castling)} />
      </div>
      {castling && (
        <div className="basis-full">
          <CastlingGuide key={position.number} position={position} />
        </div>
      )}
    </section>
  );
}
