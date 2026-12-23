import { Pause, Play } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import type { StartPositionBoard } from "@/lib/bindings";
import { type CastlingSide, castlingPieces, SQUARE, squareName } from "@/lib/chessPieces";
import { BoardSvg, PieceShape } from "./MiniBoard";
import { Button } from "./ui/button";
import { ToggleGroup, ToggleGroupItem } from "./ui/toggle-group";

/** The animation's steps and how long each stays, in ms. */
const STEPS = [
  { name: "start", ms: 1800 },
  { name: "cleared", ms: 1600 },
  { name: "castled", ms: 3400 },
] as const;
const CASTLED = 2;

const FROM = "#e3b341";
const TO = "#2f7fd1";

/**
 * How to castle from a Chess960 position, for White: an animated board (drawn, so it
 * works for every position) and the moves in words.
 */
export function CastlingGuide({ position }: { position: StartPositionBoard }) {
  const { t } = useTranslation();
  const [side, setSide] = useState<CastlingSide>("short");
  // With less motion asked for in the system, it opens still, on the finished castling.
  const [still] = useState(() => matchMedia("(prefers-reduced-motion: reduce)").matches);
  const [playing, setPlaying] = useState(!still);
  const [step, setStep] = useState(still ? CASTLED : 0);
  const castling = position.castling[side];
  const { kingFrom, kingTo, rookFrom, rookTo, mustBeEmpty } = castling;

  useEffect(() => {
    if (!playing) return;
    const timer = setTimeout(() => setStep((step + 1) % STEPS.length), STEPS[step]?.ms ?? 0);
    return () => clearTimeout(timer);
  }, [playing, step]);

  const cleared = step > 0;
  const castled = step === CASTLED;
  const kingText =
    kingFrom === kingTo
      ? t("chess960.castling.kingStays", { square: squareName(kingFrom) })
      : t("chess960.castling.kingMoves", { from: squareName(kingFrom), to: squareName(kingTo) });
  const rookText =
    rookFrom === rookTo
      ? t("chess960.castling.rookStays", { square: squareName(rookFrom) })
      : t("chess960.castling.rookMoves", { from: squareName(rookFrom), to: squareName(rookTo) });

  return (
    <div className="flex flex-wrap items-start gap-4">
      <div className="w-60 shrink-0">
        <BoardSvg
          className="size-60"
          label={`${t(`chess960.castling.${side}`)}: ${kingText} ${rookText}`}
        >
          {!castled &&
            [kingFrom, rookFrom].map((file) => (
              <rect
                key={file}
                x={file * SQUARE}
                y={7 * SQUARE}
                width={SQUARE}
                height={SQUARE}
                fill={FROM}
              />
            ))}
          {cleared &&
            [kingTo, rookTo].map((file) => (
              <rect
                key={file}
                x={file * SQUARE + 2.5}
                y={7 * SQUARE + 2.5}
                width={SQUARE - 5}
                height={SQUARE - 5}
                fill="none"
                stroke={TO}
                strokeWidth="5"
              />
            ))}
          {castlingPieces(position.backRank, castling).map((p) => {
            const x = castled ? p.toX : p.x;
            return (
              <g
                key={`${side}-${p.key}`}
                style={{
                  transform: `translate(${x}px, ${p.y}px)`,
                  opacity: p.inTheWay && cleared ? 0 : 1,
                  // Going back to the start is a jump, not a move.
                  transition: step === 0 ? "none" : "transform 1.2s ease-in-out, opacity 0.6s",
                }}
              >
                <PieceShape piece={p.piece} white={p.white} />
              </g>
            );
          })}
        </BoardSvg>
        <div className="grid grid-cols-8 text-center text-muted-foreground text-xs" aria-hidden>
          {[..."abcdefgh"].map((file) => (
            <span key={file}>{file}</span>
          ))}
        </div>
      </div>
      <div className="grid max-w-96 gap-2">
        <div className="flex flex-wrap gap-2">
          <ToggleGroup
            type="single"
            variant="outline"
            aria-label={t("chess960.castling.title")}
            value={side}
            onValueChange={(value) => {
              if (value !== "short" && value !== "long") return;
              setSide(value);
              setStep(playing ? 0 : CASTLED);
            }}
          >
            {(["short", "long"] as const).map((s) => (
              <ToggleGroupItem
                key={s}
                value={s}
                className="px-3 data-[state=on]:border-success data-[state=on]:bg-success data-[state=on]:font-semibold data-[state=on]:text-success-foreground data-[state=on]:hover:bg-success/90 data-[state=on]:hover:text-success-foreground"
              >
                {t(`chess960.castling.${s}`)}
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
          <Button variant="outline" onClick={() => setPlaying(!playing)}>
            {playing ? <Pause /> : <Play />}
            {t(playing ? "chess960.castling.pause" : "chess960.castling.play")}
          </Button>
        </div>
        <p className="font-medium text-sm">
          {kingText} {rookText}
        </p>
        {mustBeEmpty.length > 0 && (
          <p className="text-sm">
            {t("chess960.castling.mustBeEmpty", {
              squares: mustBeEmpty.map(squareName).join(", "),
            })}
          </p>
        )}
        <p className="text-muted-foreground text-sm">{t("chess960.castling.rules")}</p>
      </div>
    </div>
  );
}
