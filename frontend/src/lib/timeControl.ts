import type {
  Chess960Settings,
  RatingPool,
  Ratings_Serialize as Ratings,
  TimeControl,
} from "./bindings";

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
 * uses standard only. Chess960 uses the time control of the player's first Chess960
 * tournament; before one, standard is shown.
 */
export function localStartRating(ratings: Ratings, pool: RatingPool): number | null {
  switch (pool) {
    case "standard":
    case "checkers":
    case "chess960":
      return ratings.standard;
    case "rapid":
    case "blitz":
      return ratings[pool] ?? ratings.standard;
  }
}

/**
 * Whether FIDE rates the tournament: checkers, chess + checkers and Chess960
 * aren't, so they have no FIDE rating changes or TRF export.
 */
export function isFideRated(settings: {
  timeControl: TimeControl;
  mixedGames?: boolean;
  chess960?: Chess960Settings | null;
}): boolean {
  return settings.timeControl !== "checkers" && !settings.mixedGames && !settings.chess960;
}
