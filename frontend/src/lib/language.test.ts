import { describe, expect, it } from "vitest";
import { pickInitialLanguage } from "./language";

describe("pickInitialLanguage", () => {
  it("uses a supported system language", () => {
    expect(pickInitialLanguage(["en-US"])).toBe("en");
    expect(pickInitialLanguage(["lt-LT"])).toBe("lt");
    expect(pickInitialLanguage(["LT"])).toBe("lt");
  });

  it("takes the first supported language in preference order", () => {
    expect(pickInitialLanguage(["de-DE", "en-GB", "lt"])).toBe("en");
  });

  it("falls back to Lithuanian", () => {
    expect(pickInitialLanguage(["de-DE", "pl"])).toBe("lt");
    expect(pickInitialLanguage([])).toBe("lt");
  });
});
