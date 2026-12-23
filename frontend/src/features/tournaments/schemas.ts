import { z } from "zod";
import type {
  ErrorCode,
  GameResult,
  SettingsInput_Deserialize as SettingsInput,
  TournamentSettings_Serialize as TournamentSettings,
} from "@/lib/bindings";
import { drawStartPosition, isStartPosition } from "@/lib/chessPieces";
import { DEFAULT_TIEBREAKS, isSwissOnlyTiebreak, TIEBREAKS, TIME_CONTROLS, today } from "./lib";

// Mirrors the Rust rules in duelio-domain (settings.rs). Rust has the final say;
// these only give feedback while typing. Messages are i18n keys.
export const MAX_TEXT_LEN = 200;

const errorKey = (code: ErrorCode) => `errors.${code}`;
const charCount = (text: string) => [...text].length;
const optionalText = z
  .string()
  .trim()
  .refine((v) => charCount(v) <= MAX_TEXT_LEN, errorKey("textTooLong"));
const isoDate = z.string().regex(/^\d{4}-\d{2}-\d{2}$/, "tournaments.form.dateRequired");
/** Mirrors `SwissSettings::MAX_ROUNDS`. */
export const MAX_SWISS_ROUNDS = 99;
const wholeNumber = (max: number, message: string) =>
  z.number({ error: message }).int(message).min(0, message).max(max, message);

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
    pairingSystem: z.enum(["singleRoundRobin", "doubleRoundRobin", "swissDutch"]),
    doubleRoundRobinOrder: z.enum(["fideRecommended", "plainBerger"]),
    byePoints: z.enum(["zero", "half", "one"]),
    tiebreaks: z
      .array(z.enum(TIEBREAKS))
      .refine((list) => new Set(list).size === list.length, errorKey("duplicateTiebreak")),
    // Swiss only; kept (and sent) for round-robin too, where Rust ignores them.
    swissRounds: z.number({ error: errorKey("invalidRoundCount") }),
    swissFirstColor: z.enum(["lot", "white", "black"]),
    swissMaxHalfByes: wholeNumber(MAX_SWISS_ROUNDS, "tournaments.form.wholeNumber"),
    swissNoHalfByesLast: wholeNumber(MAX_SWISS_ROUNDS, "tournaments.form.wholeNumber"),
    ratedLocally: z.boolean(),
    mixedGames: z.boolean(),
    chess960: z.boolean(),
    /** Chess960: one position all tournament, not a new one each round. */
    samePosition: z.boolean(),
    startPosition: z.number({ error: "chess960.numberRange" }),
  })
  .refine(
    (v) =>
      v.pairingSystem !== "swissDutch" ||
      (Number.isInteger(v.swissRounds) && v.swissRounds >= 1 && v.swissRounds <= MAX_SWISS_ROUNDS),
    { message: errorKey("invalidRoundCount"), path: ["swissRounds"] },
  )
  .refine((v) => v.pairingSystem === "swissDutch" || !v.tiebreaks.some(isSwissOnlyTiebreak), {
    message: errorKey("buchholzOnlyInSwiss"),
    path: ["tiebreaks"],
  })
  .refine((v) => !v.chess960 || !v.samePosition || isStartPosition(v.startPosition), {
    message: "chess960.numberRange",
    path: ["startPosition"],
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
    ...swissFormDefaults,
    ratedLocally: true,
    mixedGames: false,
    chess960: false,
    samePosition: false,
    startPosition: drawStartPosition(),
  };
}

/** Mirrors `SwissSettings::default()`. */
const swissFormDefaults = {
  swissRounds: 7,
  swissFirstColor: "lot",
  swissMaxHalfByes: 1,
  swissNoHalfByesLast: 2,
} as const satisfies Partial<SettingsFormValues>;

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
    swissRounds: s.swiss.rounds,
    swissFirstColor: s.swiss.firstColor,
    swissMaxHalfByes: s.swiss.maxHalfByes,
    swissNoHalfByesLast: s.swiss.noHalfByesLast,
    ratedLocally: s.ratedLocally,
    mixedGames: s.mixedGames,
    chess960: s.chess960 !== null,
    samePosition: s.chess960 !== null && s.chess960.samePosition !== null,
    startPosition: s.chess960?.samePosition ?? drawStartPosition(),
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
    swiss: {
      rounds: v.swissRounds,
      firstColor: v.swissFirstColor,
      maxHalfByes: v.swissMaxHalfByes,
      noHalfByesLast: v.swissNoHalfByesLast,
    },
    ratedLocally: v.ratedLocally,
    // Chess + checkers needs a chess time control (Rust checks it too).
    mixedGames: v.mixedGames && v.timeControl !== "checkers",
    chess960: v.chess960 ? { samePosition: v.samePosition ? v.startPosition : null } : null,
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
    case "buchholzOnlyInSwiss":
      return "tiebreaks";
    case "invalidRoundCount":
      return "swissRounds";
    default:
      return null;
  }
}

/** Mirrors `MAX_CORRECTION_REASON_LEN` in duelio-domain (lifecycle.rs). */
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
