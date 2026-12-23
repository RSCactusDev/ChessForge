import { Eye, EyeOff } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { CastlingGuide } from "@/components/CastlingGuide";
import { MiniBoard, pieceLetters } from "@/components/MiniBoard";
import { Button } from "@/components/ui/button";
import { useStartPosition } from "../queries";
import { CastlingButton } from "./CastlingButton";

const hiddenKey = (tournament: number) => `chess960.boardHidden.${tournament}`;

/**
 * The Chess960 position played all tournament, on a small board that can be hidden.
 * Hiding is remembered on this computer, for this tournament. Give it the tournament as
 * `key`, so switching groups reads that group's choice.
 */
export function TournamentStartPosition({
  tournament,
  number,
}: {
  tournament: number;
  number: number;
}) {
  const { t } = useTranslation();
  const position = useStartPosition(number).data;
  const [hidden, setHidden] = useState(() => localStorage.getItem(hiddenKey(tournament)) !== null);
  const [castling, setCastling] = useState(false);
  const toggle = () => {
    if (hidden) localStorage.removeItem(hiddenKey(tournament));
    else localStorage.setItem(hiddenKey(tournament), "1");
    setHidden(!hidden);
  };
  if (!position) return null;

  return (
    <section
      className="flex flex-wrap items-start gap-4 rounded-md border p-4"
      aria-labelledby="tournament-position-title"
    >
      {!hidden && <MiniBoard position={position} />}
      <div className="grid gap-2">
        <h2 id="tournament-position-title" className="font-semibold">
          {t("chess960.position", { number: position.number })}
        </h2>
        <p className="tracking-widest">{pieceLetters(position.backRank, t)}</p>
        {!hidden && (
          <>
            <p className="text-muted-foreground text-sm">{t("chess960.allRoundsHint")}</p>
            <CastlingButton open={castling} onToggle={() => setCastling(!castling)} />
          </>
        )}
      </div>
      <Button variant="outline" className="ml-auto" aria-expanded={!hidden} onClick={toggle}>
        {hidden ? <Eye /> : <EyeOff />}
        {t(hidden ? "chess960.showBoard" : "chess960.hideBoard")}
      </Button>
      {!hidden && castling && (
        <div className="basis-full">
          <CastlingGuide position={position} />
        </div>
      )}
    </section>
  );
}
