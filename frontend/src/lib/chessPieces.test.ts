import { describe, expect, it } from "vitest";
import type { BackRankPiece } from "./bindings";
import {
  castlingPieces,
  DARK_SQUARES,
  drawStartPosition,
  isStartPosition,
  squareName,
  startingPieces,
} from "./chessPieces";

describe("Chess960 board", () => {
  it("draws every position from 0 to 959, and never outside", () => {
    expect(drawStartPosition(() => 0)).toBe(0);
    expect(drawStartPosition(() => 959)).toBe(959);
    expect(drawStartPosition(() => 960)).toBe(0);
    // The incomplete last 960 is drawn again.
    const draws = [2 ** 32 - 1, 518];
    expect(drawStartPosition(() => draws.shift() ?? 0)).toBe(518);
    expect(isStartPosition(drawStartPosition())).toBe(true);
    expect([-1, 960, 1.5, Number.NaN].some(isStartPosition)).toBe(false);
  });

  it("puts White's pieces at the bottom and Black's opposite, a1 on a dark square", () => {
    const rank: BackRankPiece[] = [
      "rook",
      "knight",
      "bishop",
      "queen",
      "king",
      "bishop",
      "knight",
      "rook",
    ];
    const pieces = startingPieces(rank);
    expect(pieces).toHaveLength(32);
    const kings = pieces.filter((p) => p.piece === "king");
    expect(kings.map((k) => [k.white, k.x, k.y])).toEqual([
      [false, 180, 0],
      [true, 180, 315],
    ]);
    expect(DARK_SQUARES).toContain("M0 315h45");
    expect(DARK_SQUARES.match(/M/g)).toHaveLength(32);
  });

  it("moves only the king and its rook when castling, and clears what's in the way", () => {
    // BBQNNRKR, castling long: king g1 to c1, rook f1 to d1.
    const rank: BackRankPiece[] = [
      "bishop",
      "bishop",
      "queen",
      "knight",
      "knight",
      "rook",
      "king",
      "rook",
    ];
    const pieces = castlingPieces(rank, {
      kingFrom: 6,
      kingTo: 2,
      rookFrom: 5,
      rookTo: 3,
      mustBeEmpty: [2, 3, 4],
    });
    expect(pieces).toHaveLength(16);
    const moved = pieces.filter((p) => p.toX !== p.x);
    expect(moved.map((p) => [p.piece, p.toX / 45])).toEqual([
      ["rook", 3],
      ["king", 2],
    ]);
    expect(pieces.filter((p) => p.inTheWay).map((p) => p.piece)).toEqual([
      "queen",
      "knight",
      "knight",
    ]);
    expect(pieces.at(-1)?.piece).toBe("king");
    expect([0, 6].map(squareName)).toEqual(["a1", "g1"]);
  });
});
