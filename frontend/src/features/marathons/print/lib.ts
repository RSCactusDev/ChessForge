import type { PrintT } from "@/components/print/usePrintT";
import type { Language, MarathonId, MarathonStage } from "@/lib/bindings";

/** Stage columns ("22½ (1–2)") that still fit on a portrait A4 page. */
const PORTRAIT_STAGES = 4;

export function marathonNeedsLandscape(stages: number): boolean {
  return stages > PORTRAIT_STAGES;
}

/** PDF points left for the stage columns: A4 less margins, place, name and the last three columns. */
const STAGE_SPACE = { portrait: 595 - 64 - 30 - 152 - 120, landscape: 842 - 64 - 30 - 152 - 150 };

/** Width of one PDF stage column: 58 pt, narrower when many stages must fit. */
export function stageColumnWidth(stages: number): number {
  const space = STAGE_SPACE[marathonNeedsLandscape(stages) ? "landscape" : "portrait"];
  return Math.min(58, Math.floor(space / Math.max(stages, 1)));
}

/** The route of the marathon standings printout. */
export function marathonPrintPath(id: MarathonId, language: Language): string {
  return `/print/marathons/${id}?${new URLSearchParams({ lang: language })}`;
}

/** "final", "after round 3 of 7" or "not counted yet", for the stage list. */
export function stageStatus(stage: MarathonStage, { t }: PrintT): string {
  if (!stage.counted) return t("marathons.print.stageNotCounted");
  if (stage.afterRound >= stage.roundCount) return t("marathons.print.stageFinal");
  return t("marathons.print.stageAfter", { round: stage.afterRound, rounds: stage.roundCount });
}
