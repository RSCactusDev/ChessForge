import type { TFunction } from "i18next";
import type { ErrorCode } from "@/lib/bindings";

// A Record forces a compile error here when Rust adds a new ErrorCode.
const KNOWN_CODES: Record<ErrorCode, true> = {
  eventNameEmpty: true,
  groupNameEmpty: true,
  duplicateGroupName: true,
  eventNameTooLong: true,
  tooFewGroups: true,
  tournamentListedTwice: true,
  alreadyInEvent: true,
  eventNotFound: true,
  eventChanged: true,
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
  notDraft: true,
  deleteNotConfirmed: true,
  settingsFixedAfterStart: true,
  playerAlreadyEntered: true,
  playerNotInTournament: true,
  noPlayers: true,
  invalidStartNumbers: true,
  duplicateTournamentPlayerId: true,
  inconsistentStartNumbers: true,
  inconsistentRounds: true,
  notSeeded: true,
  tooFewPlayers: true,
  notStarted: true,
  previousRoundNotClosed: true,
  allRoundsPaired: true,
  invalidPairings: true,
  roundNotFound: true,
  boardNotFound: true,
  roundAlreadyPublished: true,
  roundNotOpenForResults: true,
  roundClosed: true,
  roundNotClosed: true,
  missingResults: true,
  resultSetByWithdrawal: true,
  correctionReasonEmpty: true,
  correctionReasonTooLong: true,
  correctionUnchanged: true,
  noResultToCorrect: true,
  alreadyWithdrawn: true,
  nameEmpty: true,
  endBeforeStart: true,
  duplicateTiebreak: true,
  tournamentNotFound: true,
  invalidKFactor: true,
  notPdfFile: true,
  notTrfFile: true,
  pairingProgramMissing: true,
  pairingProgramFailed: true,
  noValidPairing: true,
  notFideListFile: true,
  fileNotRead: true,
  notFideList: true,
  fileNotSaved: true,
  invalidRoundCount: true,
  buchholzOnlyInSwiss: true,
  tooManyRounds: true,
  absencesOnlyInSwiss: true,
  tooManyHalfByes: true,
  halfByeNotAllowed: true,
  playerWithdrawn: true,
  annulOnlyInRoundRobin: true,
  marathonNotFound: true,
  marathonNameEmpty: true,
  marathonNameTooLong: true,
  invalidPlacePoints: true,
  placePointsMissing: true,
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
