import { describe, expect, it } from "vitest";
import { formatPlacePoints, parsePlacePoints, stagePlace, stageProgress, stageScore } from "./lib";
import { marathonFieldOfError, marathonFormSchema, toMarathonInput } from "./schemas";

describe("place points", () => {
  it("reads commas, semicolons and spaces", () => {
    expect(parsePlacePoints("25, 20,16 ;13  11")).toEqual([25, 20, 16, 13, 11]);
    expect(parsePlacePoints("  ")).toEqual([]);
    expect(formatPlacePoints([25, 20, 16])).toBe("25, 20, 16");
  });

  it("refuses anything but whole numbers from 0 to 1000", () => {
    expect(parsePlacePoints("25, -1")).toBeNull();
    expect(parsePlacePoints("2.5")).toBeNull();
    expect(parsePlacePoints("1001")).toBeNull();
    expect(parsePlacePoints("x")).toBeNull();
    expect(parsePlacePoints(Array(501).fill("1").join(","))).toBeNull();
    expect(parsePlacePoints("0, 1000")).toEqual([0, 1000]);
  });
});

describe("marathon form", () => {
  const valid = { name: " Žiemos maratonas ", scoring: "points" as const, placePoints: "" };

  it("needs a name, and a table only for place points", () => {
    expect(marathonFormSchema.safeParse(valid).success).toBe(true);
    expect(marathonFormSchema.safeParse({ ...valid, name: " " }).error?.issues[0]?.message).toBe(
      "errors.marathonNameEmpty",
    );
    expect(
      marathonFormSchema.safeParse({ ...valid, scoring: "placePoints" }).error?.issues[0]?.message,
    ).toBe("errors.placePointsMissing");
    expect(
      marathonFormSchema.safeParse({ ...valid, placePoints: "5, x" }).error?.issues[0]?.message,
    ).toBe("errors.invalidPlacePoints");
  });

  it("sends the parsed table and maps Rust errors to fields", () => {
    expect(toMarathonInput({ ...valid, scoring: "placePoints", placePoints: "10, 5" })).toEqual({
      name: " Žiemos maratonas ",
      scoring: "placePoints",
      placePoints: [10, 5],
    });
    expect(marathonFieldOfError("marathonNameTooLong")).toBe("name");
    expect(marathonFieldOfError("placePointsMissing")).toBe("placePoints");
    expect(marathonFieldOfError("database")).toBeNull();
  });
});

describe("standings cells", () => {
  it("shows the stage score, its place and how far a stage has got", () => {
    const result = { points: 7, place: 3, placeTo: 4, score: 29 };
    expect(stageScore(result)).toBe("14½");
    expect(stagePlace(result)).toBe("3–4");
    expect(stageScore(null)).toBe("");
    const stage = { tournament: 1, name: "1 etapas", counted: true, afterRound: 3, roundCount: 7 };
    expect(stageProgress(stage)).toBe("3/7");
    expect(stageProgress({ ...stage, counted: false, afterRound: 0 })).toBeNull();
  });
});
