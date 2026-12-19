import type { Ratings_Serialize as Ratings, TimeControl } from "./bindings";

/** The rating a player uses in a time control: checkers uses the chess standard rating. */
export function ratingIn(ratings: Ratings, timeControl: TimeControl): number | null {
  return timeControl === "checkers" ? ratings.standard : ratings[timeControl];
}

/** Whether FIDE rates this time control (checkers isn't: no FIDE rating changes or TRF). */
export function isFideRated(timeControl: TimeControl): boolean {
  return timeControl !== "checkers";
}
