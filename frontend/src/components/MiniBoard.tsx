import { cn } from "cn";
import { useTranslation } from "react-i18next";
import type { BackRankPiece, StartPositionBoard } from "@/lib/bindings";
import {
  BOARD,
  DARK_SQUARE,
  DARK_SQUARES,
  LIGHT_SQUARE,
  PIECE_DARK,
  PIECE_LIGHT,
  PIECE_PATHS,
  startingPieces,
} from "@/lib/chessPieces";

/** The back rank in the language's piece letters: "RNBQKBNR" / "BŽRVKRŽB". */
export function pieceLetters(
  backRank: readonly BackRankPiece[],
  t: (key: `chess960.pieces.${BackRankPiece}`) => string,
): string {
  return backRank.map((piece) => t(`chess960.pieces.${piece}`)).join("");
}

/** A small board with a Chess960 starting position. */
export function MiniBoard({
  position,
  className,
}: {
  position: StartPositionBoard;
  className?: string;
}) {
  const { t } = useTranslation();
  return (
    <svg
      viewBox={`-2 -2 ${BOARD + 4} ${BOARD + 4}`}
      role="img"
      aria-label={`${t("chess960.position", { number: position.number })}: ${pieceLetters(position.backRank, t)}`}
      className={cn("size-44 shrink-0", className)}
    >
      <rect width={BOARD} height={BOARD} fill={LIGHT_SQUARE} />
      <path d={DARK_SQUARES} fill={DARK_SQUARE} />
      <rect width={BOARD} height={BOARD} fill="none" stroke={PIECE_DARK} strokeWidth="3" />
      {startingPieces(position.backRank).map(({ key, piece, white, x, y }) => (
        <g key={key} transform={`translate(${x} ${y})`} strokeLinejoin="round">
          <path
            d={PIECE_PATHS[piece].shape}
            fill={white ? PIECE_LIGHT : PIECE_DARK}
            stroke={white ? PIECE_DARK : PIECE_LIGHT}
            strokeWidth={white ? 2 : 1}
          />
          {PIECE_PATHS[piece].detail && (
            <path
              d={PIECE_PATHS[piece].detail}
              fill="none"
              stroke={white ? PIECE_DARK : PIECE_LIGHT}
              strokeWidth="1.8"
              strokeLinecap="round"
            />
          )}
        </g>
      ))}
    </svg>
  );
}
