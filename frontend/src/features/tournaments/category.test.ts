import { describe, expect, it } from "vitest";
import i18n from "@/lib/i18n";
import {
  categoryLabel,
  cityOptions,
  isActive,
  NO_CATEGORY,
  parseAgeLimit,
  parseCategory,
  writeCategory,
} from "./category";

describe("category filter", () => {
  it("is kept in the address beside its other parts", () => {
    const category = { city: "Šiauliai", under: 16, sex: "female" as const };
    const search = new URLSearchParams("round=3");
    writeCategory(search, category);
    expect(search.get("round")).toBe("3");
    expect(parseCategory(new URLSearchParams(search.toString()))).toEqual(category);
    writeCategory(search, NO_CATEGORY);
    expect(search.toString()).toBe("round=3");
    expect(isActive(parseCategory(search))).toBe(false);
  });

  it("takes whole ages from 1 to 120 only", () => {
    expect(["7", " 16 ", "120"].map(parseAgeLimit)).toEqual([7, 16, 120]);
    expect(["", "0", "121", "-5", "7.5", "abc", null].map(parseAgeLimit)).toEqual(
      Array(7).fill(null),
    );
    expect(parseCategory(new URLSearchParams("under=x&sex=y"))).toEqual(NO_CATEGORY);
  });

  it("names the category in both languages", () => {
    const category = { city: "Šiauliai", under: 16, sex: "female" as const };
    expect(categoryLabel(i18n.getFixedT("lt"), category)).toBe("Šiauliai, iki 16 metų, moterys");
    expect(categoryLabel(i18n.getFixedT("en"), category)).toBe("Šiauliai, under 16, women");
    expect(categoryLabel(i18n.getFixedT("lt"), NO_CATEGORY)).toBe("");
  });

  it("lists each city once, in Lithuanian order", () => {
    const players = ["Vilnius", "Šiauliai", null, "šiauliai", " ", "Skuodas"].map((city) => ({
      city,
    }));
    expect(cityOptions(players)).toEqual(["Skuodas", "Šiauliai", "Vilnius"]);
  });
});
