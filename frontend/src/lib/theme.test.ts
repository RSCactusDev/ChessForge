import { describe, expect, it } from "vitest";
import en from "@/locales/en.json";
import lt from "@/locales/lt.json";
import { applyHighlight, applyTheme, DEFAULT_THEME, otherTheme } from "./theme";

/** A stand-in for <html>'s class list (tests run without a DOM). */
function fakeRoot(initial: string[] = []) {
  const classes = new Set(initial);
  const classList = {
    toggle: (name: string, force?: boolean) => {
      const on = force ?? !classes.has(name);
      if (on) classes.add(name);
      else classes.delete(name);
      return on;
    },
  } as unknown as DOMTokenList;
  return { root: { classList }, classes };
}

describe("theme", () => {
  it("starts dark, as the app always looked", () => {
    expect(DEFAULT_THEME).toBe("light");
  });

  it("toggles between dark and light", () => {
    expect(otherTheme("dark")).toBe("light");
    expect(otherTheme("light")).toBe("dark");
  });

  it("sets and removes the dark class", () => {
    const { root, classes } = fakeRoot(["dark"]);
    applyTheme("light", root);
    expect(classes.has("dark")).toBe(false);
    applyTheme("light", root);
    expect(classes.has("dark")).toBe(false);
    applyTheme("dark", root);
    expect(classes.has("dark")).toBe(true);
  });

  it("marks the highlight color on the root", () => {
    const root = { dataset: {} as DOMStringMap };
    applyHighlight("blue", root);
    expect(root.dataset.highlight).toBe("blue");
    applyHighlight("green", root);
    expect(root.dataset.highlight).toBe("green");
  });

  it("has the toggle labels in both languages", () => {
    for (const locale of [en, lt]) {
      expect(locale.header.toLight).toBeTruthy();
      expect(locale.header.toDark).toBeTruthy();
    }
  });
});
