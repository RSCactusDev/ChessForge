import { describe, expect, it } from "vitest";
import type {
  FideListPlayer_Serialize as FideListPlayer,
  Player_Serialize as Player,
} from "@/lib/bindings";
import { compareNames, displayName, matchesSearch, ratingChange } from "./lib";
import {
  emptyPlayerForm,
  fieldOfError,
  formValuesFromFide,
  formValuesOf,
  type PlayerFormValues,
  playerFormSchema,
  toPlayerInput,
} from "./schemas";

function player(
  surname: string,
  firstName = "Jonas",
  extra: Partial<Player["details"]> = {},
): Player {
  return {
    id: 1,
    details: {
      surname,
      firstName,
      fideId: null,
      ratings: { standard: null, rapid: null, blitz: null },
      title: null,
      city: null,
      club: null,
      birthYear: null,
      sex: null,
      ...extra,
    },
  };
}

/** The i18n keys of every failing field. */
function errors(values: Partial<PlayerFormValues>): Record<string, string> {
  const result = playerFormSchema.safeParse({
    ...emptyPlayerForm,
    surname: "A",
    firstName: "B",
    ...values,
  });
  if (result.success) return {};
  return Object.fromEntries(result.error.issues.map((i) => [String(i.path[0]), i.message]));
}

describe("player form checks match the Rust rules", () => {
  it("needs both names, trimmed", () => {
    expect(errors({ surname: "   " })).toEqual({ surname: "errors.surnameEmpty" });
    expect(errors({ firstName: "" })).toEqual({ firstName: "errors.firstNameEmpty" });
  });

  it("counts characters, not UTF-16 units (max 100)", () => {
    expect(errors({ surname: "Ž".repeat(100) })).toEqual({});
    expect(errors({ surname: "Ž".repeat(101) })).toEqual({ surname: "errors.textTooLong" });
    expect(errors({ club: "♞".repeat(100) })).toEqual({});
    expect(errors({ city: "x".repeat(101) })).toEqual({ city: "errors.textTooLong" });
    expect(errors({ club: "x".repeat(101) })).toEqual({ club: "errors.textTooLong" });
  });

  it("checks number ranges", () => {
    expect(
      errors({ fideId: "999999999", standardRating: "1", blitzRating: "3500", birthYear: "2100" }),
    ).toEqual({});
    expect(errors({ fideId: "0" })).toEqual({ fideId: "errors.invalidFideId" });
    expect(errors({ fideId: "1000000000" })).toEqual({ fideId: "errors.invalidFideId" });
    expect(errors({ rapidRating: "3501" })).toEqual({ rapidRating: "errors.invalidRating" });
    expect(errors({ standardRating: "21.5" })).toEqual({ standardRating: "errors.invalidRating" });
    expect(errors({ birthYear: "1899" })).toEqual({ birthYear: "errors.invalidBirthYear" });
  });

  it("converts to command input and back", () => {
    const values: PlayerFormValues = {
      surname: "  Žemaitytė ",
      firstName: "Eglė",
      fideId: "12345678",
      standardRating: "2150",
      rapidRating: "",
      blitzRating: "2080",
      title: "WFM",
      city: "  ",
      club: "  ",
      birthYear: "2008",
      sex: "female",
    };
    const input = toPlayerInput(values);
    expect(input).toEqual({
      surname: "Žemaitytė",
      firstName: "Eglė",
      fideId: 12345678,
      standardRating: 2150,
      rapidRating: null,
      blitzRating: 2080,
      title: "WFM",
      city: null,
      club: null,
      birthYear: 2008,
      sex: "female",
    });
    const saved = player("Žemaitytė", "Eglė", {
      fideId: 12345678,
      ratings: { standard: 2150, rapid: null, blitz: 2080 },
      title: "WFM",
      birthYear: 2008,
      sex: "female",
    });
    expect(toPlayerInput(formValuesOf(saved))).toEqual(input);
  });

  it("maps Rust error codes to fields", () => {
    expect(fieldOfError("duplicateFideId")).toBe("fideId");
    expect(fieldOfError("surnameEmpty")).toBe("surname");
    expect(fieldOfError("database")).toBeNull();
  });
});

describe("player names", () => {
  it("sort in Lithuanian alphabetical order", () => {
    const names = [
      "Žukas",
      "Zabiela",
      "Čepas",
      "Cibulskis",
      "Šimkus",
      "Stankus",
      "Ąžuolas",
      "Adomaitis",
      "Ylius",
      "Ivanauskas",
    ];
    const sorted = names
      .map((n) => player(n))
      .sort(compareNames)
      .map((p) => p.details.surname);
    expect(sorted).toEqual([
      "Adomaitis",
      "Ąžuolas",
      "Cibulskis",
      "Čepas",
      "Ylius",
      "Ivanauskas",
      "Stankus",
      "Šimkus",
      "Zabiela",
      "Žukas",
    ]);
  });

  it("use the first name when surnames are equal", () => {
    expect(
      compareNames(player("Kazlauskas", "Ona"), player("Kazlauskas", "Antanas")),
    ).toBeGreaterThan(0);
  });

  it("display as Surname, First name", () => {
    expect(displayName(player("Žemaitytė", "Eglė"))).toBe("Žemaitytė, Eglė");
  });
});

describe("player search", () => {
  const p = player("Žemaitytė", "Eglė", { fideId: 12345678, city: "Šiauliai", club: "Bokštas" });

  it("ignores case and accents", () => {
    expect(matchesSearch(p, "zemaityte")).toBe(true);
    expect(matchesSearch(p, "ŽEMAI")).toBe(true);
    expect(matchesSearch(p, "egle zem")).toBe(true);
  });

  it("finds FIDE IDs and clubs, and matches everyone when empty", () => {
    expect(matchesSearch(p, "1234")).toBe(true);
    expect(matchesSearch(p, "bokst")).toBe(true);
    expect(matchesSearch(p, "  ")).toBe(true);
    expect(matchesSearch(p, "Petraitis")).toBe(false);
  });
});

describe("filling the form from the FIDE list", () => {
  const fide: FideListPlayer = {
    fideId: 12801259,
    surname: "Cmilyte",
    firstName: "Viktorija",
    federation: "LTU",
    sex: "female",
    title: "GM",
    standardRating: 2538,
    rapidRating: null,
    blitzRating: 2438,
    birthYear: 1983,
    inactive: true,
  };

  it("fills every field the list has, and the result passes the form's checks", () => {
    const values = formValuesFromFide(fide);
    expect(values).toEqual({
      surname: "Cmilyte",
      firstName: "Viktorija",
      fideId: "12801259",
      standardRating: "2538",
      rapidRating: "",
      blitzRating: "2438",
      title: "GM",
      city: "",
      club: "",
      birthYear: "1983",
      sex: "female",
    });
    expect(playerFormSchema.safeParse(values).success).toBe(true);
  });

  it("leaves the first name empty when the list has none, so the form asks for it", () => {
    const values = formValuesFromFide({ ...fide, firstName: "", title: null, sex: null });
    expect(values.title).toBe("none");
    expect(playerFormSchema.safeParse(values).success).toBe(false);
  });
});

describe("rating changes", () => {
  it("shows old → new, unrated as –, and a single number when unchanged", () => {
    expect(ratingChange(1800, 1812)).toBe("1800 → 1812");
    expect(ratingChange(null, 1750)).toBe("– → 1750");
    expect(ratingChange(1990, null)).toBe("1990 → –");
    expect(ratingChange(1900, 1900)).toBe("1900");
    expect(ratingChange(null, null)).toBe("–");
  });
});
