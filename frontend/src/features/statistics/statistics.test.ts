import { describe, expect, it } from "vitest";
import { formatShare, halfPoints, parseStatisticsSearch, ratingTicks, statisticsPath } from "./lib";

describe("statistics address", () => {
  it("round-trips the filter and the player", () => {
    const path = statisticsPath({ year: 2026, game: "checkers" }, 7);
    expect(path).toBe("/statistics?year=2026&game=checkers&player=7");
    expect(parseStatisticsSearch(new URLSearchParams(path.split("?")[1]))).toEqual({
      year: 2026,
      game: "checkers",
      player: 7,
    });
    expect(statisticsPath({ year: null, game: null })).toBe("/statistics");
  });

  it("ignores values that make no sense", () => {
    const search = new URLSearchParams("year=abc&game=go&player=-1");
    expect(parseStatisticsSearch(search)).toEqual({ year: null, game: null, player: null });
  });
});

describe("statistics numbers", () => {
  it("formats shares, also of nothing", () => {
    expect(formatShare(1, 4, "en-GB")).toBe("25%");
    expect(formatShare(0, 0, "en-GB")).toBe("0%");
    expect(halfPoints({ wins: 3, draws: 1, losses: 2 })).toBe(7);
  });

  it("puts a few round rating ticks around every rating", () => {
    expect(ratingTicks([1200, 1214])).toEqual([1200, 1210, 1220]);
    expect(ratingTicks([1200])).toEqual([1200, 1210]);
    for (const ratings of [
      [1187, 1743],
      [1, 3500],
      [1999, 2001],
    ]) {
      const ticks = ratingTicks(ratings);
      expect(ticks[0]).toBeLessThanOrEqual(Math.min(...ratings));
      expect(ticks.at(-1)).toBeGreaterThanOrEqual(Math.max(...ratings));
      expect(ticks.length).toBeLessThanOrEqual(5);
    }
  });
});
