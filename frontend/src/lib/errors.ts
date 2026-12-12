import type { TFunction } from "i18next";
import type { ErrorCode } from "@/lib/bindings";

// A Record forces a compile error here when Rust adds a new ErrorCode.
const KNOWN_CODES: Record<ErrorCode, true> = {
  database: true,
  invalidStoredData: true,
  surnameEmpty: true,
  firstNameEmpty: true,
  textTooLong: true,
  invalidFideId: true,
  invalidRating: true,
  invalidBirthYear: true,
  duplicateFideId: true,
  playerNotFound: true,
  playerInUse: true,
};

/** Every error code a Tauri command can return. */
export const ERROR_CODES = Object.keys(KNOWN_CODES) as ErrorCode[];

export function isErrorCode(value: unknown): value is ErrorCode {
  return typeof value === "string" && Object.hasOwn(KNOWN_CODES, value);
}

/** Translates an error from a Tauri command (an `ErrorCode`) via `errors.<code>`. */
export function errorMessage(t: TFunction, error: unknown): string {
  return isErrorCode(error) ? t(`errors.${error}`) : t("errors.unknown");
}
