import type { Ratings_Serialize as Ratings, TimeControl } from "./bindings";

/**
 * The rating a player uses in a time control. In a checkers tournament the standard
 * rating holds the local checkers rating before it (Rust puts it there).
 */
export function ratingIn(ratings: Ratings, timeControl: TimeControl): number | null {
  return timeControl === "checkers" ? ratings.standard : ratings[timeControl];
}

/**
 * The FIDE rating a local rating starts from (as `calculation_rating` in Rust):
 * the time control's own, rapid and blitz falling back to standard; checkers
 * uses standard only.
 */
export function localStartRating(ratings: Ratings, timeControl: TimeControl): number | null {
  switch (timeControl) {
    case "standard":
    case "checkers":
      return ratings.standard;
    case "rapid":
    case "blitz":
      return ratings[timeControl] ?? ratings.standard;
  }
}

/**
 * Whether FIDE rates the tournament: checkers and chess + checkers aren't, so they
 * have no FIDE rating changes or TRF export.
 */
export function isFideRated(settings: { timeControl: TimeControl; mixedGames?: boolean }): boolean {
  return settings.timeControl !== "checkers" && !settings.mixedGames;
}
