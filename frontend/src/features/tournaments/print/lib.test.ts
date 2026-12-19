import { describe, expect, it } from "vitest";
import { startNumberNote } from "./lib";

describe("startNumberNote", () => {
  it("adds the start number in ranking order, not when rows are numbered by it", () => {
    expect(startNumberNote(6)).toBe(" (6)");
    expect(startNumberNote(6, [6, 2])).toBe("");
    expect(startNumberNote(null)).toBe("");
  });
});
