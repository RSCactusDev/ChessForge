import type { BackRankPiece, Castling } from "./bindings";

/**
 * The mini board's drawing, shared by the screen, the print views and the PDF. The
 * pieces are drawn shapes: chess characters look different (or are missing) in each
 * system's fonts.
 */
export type Piece = BackRankPiece | "pawn";

/** The side of one square in the drawing. */
export const SQUARE = 45;
export const BOARD = 8 * SQUARE;
export const LIGHT_SQUARE = "#f4f2ea";
export const DARK_SQUARE = "#a7b7a3";
export const PIECE_DARK = "#1f2321";
export const PIECE_LIGHT = "#ffffff";

/** Each piece in a square: its outline, and lines or dots in the outline's color. */
export const PIECE_PATHS: Record<Piece, { shape: string; detail?: string }> = {
  pawn: {
    shape:
      "M22.5 10a5 5 0 0 1 3.2 8.8c3 1.7 4.6 4.4 4.3 7.6 3 2.2 5 5.8 5 11.6h-25c0-5.8 2-9.4 5-11.6-.3-3.2 1.3-5.9 4.3-7.6A5 5 0 0 1 22.5 10z",
  },
  rook: {
    shape: "M11 39h23v-4h-3l-2-15h3v-10h-4v3h-4v-3h-3v3h-4v-3h-4v10h3l-2 15h-3z",
    detail: "M16 20h13M14 35h17",
  },
  bishop: {
    shape:
      "M22.5 5.5a2.5 2.5 0 0 1 1.9 4.4c4.6 3.3 7.6 7.6 7.6 12.3 0 3.2-1.6 5.6-3.5 7.3l1.5 4.5h4v5h-23v-5h4l1.5-4.5c-1.9-1.7-3.5-4.1-3.5-7.3 0-4.7 3-9 7.6-12.3a2.5 2.5 0 0 1 1.9-4.4z",
    detail: "M22.5 15v9M18.5 19h8M16.5 29.5h12",
  },
  queen: {
    shape: "M7.5 13l6.5 18-1.5 8h20l-1.5-8 6.5-18-8.5 9.5-2-14.5-4.5 13.5-4.5-13.5-2 14.5z",
    detail: "M14 31h17",
  },
  king: {
    shape:
      "M21 5h3v3.5h3.5v3h-3.5v3.5c5-4 13-1 12 6-.6 4.2-4 7-5.5 10l1.5 8h-19l1.5-8c-1.5-3-4.9-5.8-5.5-10-1-7 7-10 12-6v-3.5h-3.5v-3h3.5z",
    detail: "M14.5 31h16M22.5 15v16",
  },
  knight: {
    shape:
      "M14 39h20c1-12-1-24-12-28l-2-4-2.5 4.5c-4.5 2.5-6.5 7.5-9 13-.8 2 .8 4.5 3 4 2-.5 3.5-2.2 6-2.7 1.5 0 3-.8 4-1.8-.5 5-7.5 8-7.5 15z",
    detail: "M17 16.5h1.6",
  },
};

export type PlacedPiece = { key: string; piece: Piece; white: boolean; x: number; y: number };

/** Every piece of a starting position, White at the bottom. */
export function startingPieces(backRank: readonly BackRankPiece[]): PlacedPiece[] {
  const row = (pieces: readonly Piece[], white: boolean, rank: number) =>
    pieces.map((piece, file) => ({
      key: `${file}-${rank}`,
      piece,
      white,
      x: file * SQUARE,
      y: (8 - rank) * SQUARE,
    }));
  const pawns = backRank.map(() => "pawn" as const);
  return [
    ...row(backRank, false, 8),
    ...row(pawns, false, 7),
    ...row(pawns, true, 2),
    ...row(backRank, true, 1),
  ];
}

/** The dark squares as one shape (a1 is dark). */
export const DARK_SQUARES = Array.from({ length: 64 }, (_, i) => ({ col: i % 8, row: i >> 3 }))
  .filter(({ col, row }) => (col + row) % 2 === 1)
  .map(({ col, row }) => `M${col * SQUARE} ${row * SQUARE}h${SQUARE}v${SQUARE}h-${SQUARE}z`)
  .join("");

export const MAX_START_POSITION = 959;

/** Whether `n` numbers a Chess960 position (mirrors `StartPosition` in Rust). */
export const isStartPosition = (n: number) =>
  Number.isInteger(n) && n >= 0 && n <= MAX_START_POSITION;

/** A position drawn by lot, each of the 960 equally likely. */
export function drawStartPosition(
  random: () => number = () => crypto.getRandomValues(new Uint32Array(1))[0] ?? 0,
): number {
  // Numbers past the last whole 960 are drawn again, so none is more likely.
  const limit = Math.floor(2 ** 32 / 960) * 960;
  let n = random();
  while (n >= limit) n = random();
  return n % 960;
}

export type CastlingSide = "short" | "long";

/** White's square on the first rank: 0 is "a1". */
export const squareName = (file: number) => `${"abcdefgh"[file]}1`;

/** Where a piece ends up after castling, and whether it has to leave first. */
export type CastlingPiece = PlacedPiece & { toX: number; inTheWay: boolean };

/** White's pieces for the castling animation; the king is last, so it's drawn on top. */
export function castlingPieces(
  backRank: readonly BackRankPiece[],
  { kingFrom, kingTo, rookFrom, rookTo, mustBeEmpty }: Castling,
): CastlingPiece[] {
  const pieces = startingPieces(backRank)
    .filter((p) => p.white)
    .map((p) => {
      const file = p.x / SQUARE;
      const onBackRank = p.piece !== "pawn";
      const to = !onBackRank
        ? file
        : file === kingFrom
          ? kingTo
          : file === rookFrom
            ? rookTo
            : file;
      return { ...p, toX: to * SQUARE, inTheWay: onBackRank && mustBeEmpty.includes(file) };
    });
  return [...pieces.filter((p) => p.piece !== "king"), ...pieces.filter((p) => p.piece === "king")];
}
