import type { MarathonScoring, MarathonStage, StageResult } from "@/lib/bindings";
import { formatPlace, formatPoints } from "@/lib/score";

/** Mirrors `MarathonSettings::MAX_PLACES` and `MAX_PLACE_POINTS`. */
export const MAX_PLACES = 500;
export const MAX_PLACE_POINTS = 1000;

export const SCORINGS = ["points", "placePoints"] as const satisfies readonly MarathonScoring[];

/**
 * A place-points table typed as "25, 20, 16 …" (commas, semicolons or spaces);
 * `null` if any entry isn't a whole number from 0 to 1000 or there are too many.
 */
export function parsePlacePoints(text: string): number[] | null {
  const parts = text.split(/[\s,;]+/).filter((p) => p !== "");
  if (parts.length > MAX_PLACES) return null;
  const points = parts.map((p) => (/^\d+$/.test(p) ? Number(p) : Number.NaN));
  return points.every((p) => Number.isInteger(p) && p <= MAX_PLACE_POINTS) ? points : null;
}

export function formatPlacePoints(points: readonly number[]): string {
  return points.join(", ");
}

/** A stage's cell: the score it adds ("3½", "25") or "" if the player missed it. */
export function stageScore(result: StageResult | null): string {
  return result ? formatPoints(result.score) : "";
}

/** The place shown under a stage score: "2" or "3–4". */
export function stagePlace(result: StageResult | null): string {
  return result ? formatPlace(result.place, result.placeTo) : "";
}

/** How far a stage has got: "3/7" rounds counted, or null if not counted yet. */
export function stageProgress(stage: MarathonStage): string | null {
  return stage.counted ? `${stage.afterRound}/${stage.roundCount}` : null;
}
