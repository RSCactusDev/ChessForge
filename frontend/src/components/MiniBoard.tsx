import { cn } from "cn";
import type { ReactNode } from "react";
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
  type Piece,
  startingPieces,
} from "@/lib/chessPieces";

/** The back rank in the language's piece letters: "RNBQKBNR" / "BŽRVKRŽB". */
export function pieceLetters(
  backRank: readonly BackRankPiece[],
  t: (key: `chess960.pieces.${BackRankPiece}`) => string,
): string {
  return backRank.map((piece) => t(`chess960.pieces.${piece}`)).join("");
}

/** A piece on its square, in the board's drawing. */
export function PieceShape({ piece, white }: { piece: Piece; white: boolean }) {
  const { shape, detail } = PIECE_PATHS[piece];
  const line = white ? PIECE_DARK : PIECE_LIGHT;
  return (
    <g strokeLinejoin="round">
      <path
        d={shape}
        fill={white ? PIECE_LIGHT : PIECE_DARK}
        stroke={line}
        strokeWidth={white ? 2 : 1}
      />
      {detail && (
        <path d={detail} fill="none" stroke={line} strokeWidth="1.8" strokeLinecap="round" />
      )}
    </g>
  );
}

/** An empty small board; `children` are drawn on it. */
export function BoardSvg({
  label,
  className,
  children,
}: {
  label: string;
  className?: string;
  children: ReactNode;
}) {
  return (
    <svg
      viewBox={`-2 -2 ${BOARD + 4} ${BOARD + 4}`}
      role="img"
      aria-label={label}
      className={cn("size-44 shrink-0", className)}
    >
      <rect width={BOARD} height={BOARD} fill={LIGHT_SQUARE} />
      <path d={DARK_SQUARES} fill={DARK_SQUARE} />
      <rect width={BOARD} height={BOARD} fill="none" stroke={PIECE_DARK} strokeWidth="3" />
      {children}
    </svg>
  );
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
    <BoardSvg
      label={`${t("chess960.position", { number: position.number })}: ${pieceLetters(position.backRank, t)}`}
      className={className}
    >
      {startingPieces(position.backRank).map(({ key, piece, white, x, y }) => (
        <g key={key} transform={`translate(${x} ${y})`}>
          <PieceShape piece={piece} white={white} />
        </g>
      ))}
    </BoardSvg>
  );
}
