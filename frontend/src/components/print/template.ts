import type { PrintTemplate } from "@/lib/bindings";

/** The printout templates, in the order the print dialog offers them. */
export const PRINT_TEMPLATES = [
  "classical",
  "modern",
  "charming",
] as const satisfies readonly PrintTemplate[];

export function isPrintTemplate(value: unknown): value is PrintTemplate {
  return PRINT_TEMPLATES.some((t) => t === value);
}

/** Gold, silver and bronze: the disc and its rim (readable in grey too). */
export const MEDAL_COLORS = {
  1: { fill: "#f5c542", rim: "#a67c00" },
  2: { fill: "#d9dde2", rim: "#7b838c" },
  3: { fill: "#e3a374", rim: "#97542a" },
} as const;

export type MedalRank = keyof typeof MEDAL_COLORS;

/**
 * The medal for a place in final standings: places 1–3 (a shared place gets the
 * medal of its first place), and only in the charming template.
 */
export function medalRank(
  template: PrintTemplate | undefined,
  place: number,
  final: boolean,
): MedalRank | null {
  if (template !== "charming" || !final) return null;
  return place === 1 || place === 2 || place === 3 ? place : null;
}

/** A trophy in a 24×24 box: filled parts and stroked handles (drawn the same in HTML and PDF). */
export const TROPHY = {
  filled: ["M7 3h10v6a5 5 0 0 1-10 0z", "M11 13.5h2v4.5h-2z", "M8 18h8v3H8z"],
  stroked: ["M7 5H5a2 2 0 0 0 0 4h2", "M17 5h2a2 2 0 0 1 0 4h-2"],
  fill: "#f2b705",
  stroke: "#9a6a00",
} as const;

/** A five-pointed star in a 24×24 box. */
export const STAR = "M12 2l2.9 6.6 7.1.6-5.4 4.7 1.6 7-6.2-3.7-6.2 3.7 1.6-7L2 9.2l7.1-.6z";

/** The charming template's star colours, left and right of a title. */
export const STAR_COLORS = ["#4ade80", "#38bdf8"] as const;
