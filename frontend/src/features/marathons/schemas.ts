import { z } from "zod";
import type { ErrorCode, MarathonInput, MarathonSettings } from "@/lib/bindings";
import { formatPlacePoints, parsePlacePoints, SCORINGS } from "./lib";

// Mirrors the Rust rules in chessforge-domain (marathon.rs). Rust has the final
// say; these only give feedback while typing. Messages are i18n keys.
export const MAX_NAME_LEN = 200;
const errorKey = (code: ErrorCode) => `errors.${code}`;

export const marathonFormSchema = z
  .object({
    name: z
      .string()
      .trim()
      .min(1, errorKey("marathonNameEmpty"))
      .refine((v) => [...v].length <= MAX_NAME_LEN, errorKey("marathonNameTooLong")),
    scoring: z.enum(SCORINGS),
    placePoints: z.string(),
  })
  .refine((v) => parsePlacePoints(v.placePoints) !== null, {
    message: errorKey("invalidPlacePoints"),
    path: ["placePoints"],
  })
  .refine(
    (v) => v.scoring !== "placePoints" || (parsePlacePoints(v.placePoints)?.length ?? 0) > 0,
    { message: errorKey("placePointsMissing"), path: ["placePoints"] },
  );

export type MarathonFormValues = z.infer<typeof marathonFormSchema>;
export type MarathonFormField = keyof MarathonFormValues;

export function marathonFormValuesOf(settings: MarathonSettings): MarathonFormValues {
  return {
    name: settings.name,
    scoring: settings.scoring,
    placePoints: formatPlacePoints(settings.placePoints),
  };
}

export function defaultMarathonForm(placePoints: readonly number[]): MarathonFormValues {
  return { name: "", scoring: "points", placePoints: formatPlacePoints(placePoints) };
}

export function toMarathonInput(values: MarathonFormValues): MarathonInput {
  return {
    name: values.name,
    scoring: values.scoring,
    placePoints: parsePlacePoints(values.placePoints) ?? [],
  };
}

/** The form field a Rust error code belongs to, if any. */
export function marathonFieldOfError(code: ErrorCode): MarathonFormField | null {
  switch (code) {
    case "marathonNameEmpty":
    case "marathonNameTooLong":
      return "name";
    case "invalidPlacePoints":
    case "placePointsMissing":
      return "placePoints";
    default:
      return null;
  }
}
