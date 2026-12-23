import { describe, expect, it } from "vitest";
import { isFideRated, localStartRating, ratingIn } from "./timeControl";

const gulbinas = { standard: null, rapid: 1747, blitz: null };
const both = { standard: 1800, rapid: null, blitz: 1750 };

describe("time controls", () => {
  it("starts local ratings from the matching FIDE rating", () => {
    expect(localStartRating(gulbinas, "rapid")).toBe(1747);
    expect(localStartRating(gulbinas, "blitz")).toBeNull();
    expect(localStartRating(gulbinas, "standard")).toBeNull();
    expect(localStartRating(gulbinas, "checkers")).toBeNull();
    // Rapid and blitz fall back to standard; checkers uses standard.
    expect(localStartRating(both, "rapid")).toBe(1800);
    expect(localStartRating(both, "blitz")).toBe(1750);
    expect(localStartRating(both, "checkers")).toBe(1800);
  });

  it("uses the standard rating for checkers, which FIDE doesn't rate", () => {
    expect(ratingIn(both, "checkers")).toBe(1800);
    expect(isFideRated({ timeControl: "checkers" })).toBe(false);
    expect(isFideRated({ timeControl: "rapid" })).toBe(true);
    expect(isFideRated({ timeControl: "rapid", mixedGames: true })).toBe(false);
    expect(isFideRated({ timeControl: "rapid", chess960: { samePosition: null } })).toBe(false);
  });
});
