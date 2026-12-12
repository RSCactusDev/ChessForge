import { z } from "zod";
import type {
  ErrorCode,
  GameResult,
  SettingsInput_Deserialize as SettingsInput,
  TournamentSettings_Serialize as TournamentSettings,
} from "@/lib/bindings";
import { DEFAULT_TIEBREAKS, TIEBREAKS, TIME_CONTROLS, today } from "./lib";

// Mirrors the Rust rules in chessforge-domain (settings.rs). Rust has the final say;
// these only give feedback while typing. Messages are i18n keys.
export const MAX_TEXT_LEN = 200;

const errorKey = (code: ErrorCode) => `errors.${code}`;
const charCount = (text: string) => [...text].length;
const optionalText = z
  .string()
  .trim()
  .refine((v) => charCount(v) <= MAX_TEXT_LEN, errorKey("textTooLong"));
const isoDate = z.string().regex(/^\d{4}-\d{2}-\d{2}$/, "tournaments.form.dateRequired");

export const settingsFormSchema = z
  .object({
    name: z
      .string()
      .trim()
      .min(1, errorKey("nameEmpty"))
      .refine((v) => charCount(v) <= MAX_TEXT_LEN, errorKey("textTooLong")),
    place: optionalText,
    startDate: isoDate,
    endDate: isoDate,
    timeControl: z.enum(TIME_CONTROLS),
    timeControlText: optionalText,
    pairingSystem: z.enum(["singleRoundRobin", "doubleRoundRobin"]),
    doubleRoundRobinOrder: z.enum(["fideRecommended", "plainBerger"]),
    byePoints: z.enum(["zero", "half", "one"]),
    tiebreaks: z
      .array(z.enum(TIEBREAKS))
      .refine((list) => new Set(list).size === list.length, errorKey("duplicateTiebreak")),
  })
  // ISO dates compare correctly as text.
  .refine((v) => v.endDate >= v.startDate, {
    message: errorKey("endBeforeStart"),
    path: ["endDate"],
  });

export type SettingsFormValues = z.input<typeof settingsFormSchema>;
export type SettingsFormField = keyof SettingsFormValues;

export function defaultSettingsForm(): SettingsFormValues {
  const date = today();
  return {
    name: "",
    place: "",
    startDate: date,
    endDate: date,
    timeControl: "standard",
    timeControlText: "",
    pairingSystem: "singleRoundRobin",
    doubleRoundRobinOrder: "fideRecommended",
    byePoints: "zero",
    tiebreaks: [...DEFAULT_TIEBREAKS],
  };
}

export function settingsFormValuesOf(s: TournamentSettings): SettingsFormValues {
  return {
    name: s.name,
    place: s.place ?? "",
    startDate: s.startDate,
    endDate: s.endDate,
    timeControl: s.timeControl,
    timeControlText: s.timeControlText ?? "",
    pairingSystem: s.pairingSystem,
    doubleRoundRobinOrder: s.doubleRoundRobinOrder,
    byePoints: s.byePoints,
    tiebreaks: [...s.tiebreaks],
  };
}

const orNull = (text: string) => (text.trim() === "" ? null : text.trim());

export function toSettingsInput(v: SettingsFormValues): SettingsInput {
  return {
    name: v.name.trim(),
    place: orNull(v.place),
    startDate: v.startDate,
    endDate: v.endDate,
    timeControl: v.timeControl,
    timeControlText: orNull(v.timeControlText),
    pairingSystem: v.pairingSystem,
    doubleRoundRobinOrder: v.doubleRoundRobinOrder,
    byePoints: v.byePoints,
    tiebreaks: v.tiebreaks,
  };
}

/** The form field a Rust error code belongs to, if it's about one field. */
export function settingsFieldOfError(code: ErrorCode): SettingsFormField | null {
  switch (code) {
    case "nameEmpty":
      return "name";
    case "endBeforeStart":
      return "endDate";
    case "duplicateTiebreak":
      return "tiebreaks";
    default:
      return null;
  }
}

/** Mirrors `MAX_CORRECTION_REASON_LEN` in chessforge-domain (lifecycle.rs). */
export const MAX_CORRECTION_REASON_LEN = 500;

/**
 * What's wrong with a correction before it's sent (Rust has the final say), as an
 * error code: no new result, the same result, or a missing or too long reason.
 */
export function correctionProblem(
  current: GameResult | null,
  corrected: GameResult | null,
  reason: string,
): ErrorCode | null {
  if (corrected === null || corrected === current) return "correctionUnchanged";
  const trimmed = reason.trim();
  if (trimmed === "") return "correctionReasonEmpty";
  if ([...trimmed].length > MAX_CORRECTION_REASON_LEN) return "correctionReasonTooLong";
  return null;
}
