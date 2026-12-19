import { z } from "zod";
import type {
  ErrorCode,
  FideListPlayer_Serialize as FideListPlayer,
  Player_Serialize as Player,
  PlayerInput_Deserialize as PlayerInput,
  Sex,
  Title,
} from "@/lib/bindings";

// Mirrors the Rust rules in chessforge-domain (player.rs). Rust has the final say;
// these only give feedback while typing. Messages are i18n keys.
export const MAX_TEXT_LEN = 100;
export const FIDE_ID_RANGE = [1, 999_999_999] as const;
export const RATING_RANGE = [1, 3500] as const;
export const BIRTH_YEAR_RANGE = [1900, 2100] as const;

export const TITLES = [
  "GM",
  "IM",
  "FM",
  "CM",
  "WGM",
  "WIM",
  "WFM",
  "WCM",
] as const satisfies readonly Title[];
export const SEXES = ["male", "female"] as const satisfies readonly Sex[];

/** Select value for "no title" / "not given" (Radix Select can't use ""). */
export const NONE = "none";

const errorKey = (code: ErrorCode) => `errors.${code}`;

/** Characters, not UTF-16 units, like Rust's `chars().count()`. */
const charCount = (text: string) => [...text].length;

const requiredText = (empty: ErrorCode) =>
  z
    .string()
    .trim()
    .min(1, errorKey(empty))
    .refine((v) => charCount(v) <= MAX_TEXT_LEN, errorKey("textTooLong"));

/** An optional whole number in a range, typed as text ("" = empty). */
const optionalNumber = ([min, max]: readonly [number, number], invalid: ErrorCode) =>
  z
    .string()
    .trim()
    .refine(
      (v) => v === "" || (/^\d+$/.test(v) && Number(v) >= min && Number(v) <= max),
      errorKey(invalid),
    );

/** A city or club name: may be empty, at most MAX_TEXT_LEN characters. */
const optionalText = () =>
  z
    .string()
    .trim()
    .refine((v) => charCount(v) <= MAX_TEXT_LEN, errorKey("textTooLong"));

export const playerFormSchema = z.object({
  surname: requiredText("surnameEmpty"),
  firstName: requiredText("firstNameEmpty"),
  fideId: optionalNumber(FIDE_ID_RANGE, "invalidFideId"),
  standardRating: optionalNumber(RATING_RANGE, "invalidRating"),
  rapidRating: optionalNumber(RATING_RANGE, "invalidRating"),
  blitzRating: optionalNumber(RATING_RANGE, "invalidRating"),
  title: z.enum([NONE, ...TITLES]),
  city: optionalText(),
  club: optionalText(),
  birthYear: optionalNumber(BIRTH_YEAR_RANGE, "invalidBirthYear"),
  sex: z.enum([NONE, ...SEXES]),
});

export type PlayerFormValues = z.input<typeof playerFormSchema>;
export type PlayerFormField = keyof PlayerFormValues;

export const emptyPlayerForm: PlayerFormValues = {
  surname: "",
  firstName: "",
  fideId: "",
  standardRating: "",
  rapidRating: "",
  blitzRating: "",
  title: NONE,
  city: "",
  club: "",
  birthYear: "",
  sex: NONE,
};

const text = (n: number | null) => (n === null ? "" : String(n));
const number = (v: string) => (v.trim() === "" ? null : Number(v.trim()));

/** Form values filled in from a FIDE rating list entry. City and club stay empty. */
export function formValuesFromFide(p: FideListPlayer): PlayerFormValues {
  return {
    surname: p.surname,
    firstName: p.firstName,
    fideId: String(p.fideId),
    standardRating: text(p.standardRating),
    rapidRating: text(p.rapidRating),
    blitzRating: text(p.blitzRating),
    title: p.title ?? NONE,
    city: "",
    club: "",
    birthYear: text(p.birthYear),
    sex: p.sex ?? NONE,
  };
}

/** Form values for editing an existing player. */
export function formValuesOf(player: Player): PlayerFormValues {
  const d = player.details;
  return {
    surname: d.surname,
    firstName: d.firstName,
    fideId: text(d.fideId),
    standardRating: text(d.ratings.standard),
    rapidRating: text(d.ratings.rapid),
    blitzRating: text(d.ratings.blitz),
    title: d.title ?? NONE,
    city: d.city ?? "",
    club: d.club ?? "",
    birthYear: text(d.birthYear),
    sex: d.sex ?? NONE,
  };
}

/** The command input for checked form values. */
export function toPlayerInput(values: PlayerFormValues): PlayerInput {
  return {
    surname: values.surname.trim(),
    firstName: values.firstName.trim(),
    fideId: number(values.fideId),
    standardRating: number(values.standardRating),
    rapidRating: number(values.rapidRating),
    blitzRating: number(values.blitzRating),
    title: values.title === NONE ? null : values.title,
    city: values.city.trim() === "" ? null : values.city.trim(),
    club: values.club.trim() === "" ? null : values.club.trim(),
    birthYear: number(values.birthYear),
    sex: values.sex === NONE ? null : values.sex,
  };
}

/** The form field a Rust error code belongs to, if it's about one field. */
export function fieldOfError(code: ErrorCode): PlayerFormField | null {
  switch (code) {
    case "surnameEmpty":
      return "surname";
    case "firstNameEmpty":
      return "firstName";
    case "invalidFideId":
    case "duplicateFideId":
      return "fideId";
    case "invalidBirthYear":
      return "birthYear";
    default:
      return null;
  }
}
