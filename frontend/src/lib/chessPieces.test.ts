import { describe, expect, it } from "vitest";
import type { BackRankPiece } from "./bindings";
import { DARK_SQUARES, drawStartPosition, isStartPosition, startingPieces } from "./chessPieces";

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
});
