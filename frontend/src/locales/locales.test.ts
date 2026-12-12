import { describe, expect, it } from "vitest";
import { ERROR_CODES } from "@/lib/errors";
import en from "./en.json";
import lt from "./lt.json";

type Tree = { [key: string]: string | Tree };

const PLURAL_SUFFIX = /_(zero|one|two|few|many|other)$/;

/** All leaf keys as dotted paths, e.g. "players.addButton". */
function leafKeys(tree: Tree, prefix = ""): string[] {
  return Object.entries(tree).flatMap(([key, value]) => {
    const path = prefix ? `${prefix}.${key}` : key;
    return typeof value === "string" ? [path] : leafKeys(value, path);
  });
}

/** Keys with plural suffixes collapsed, since each language has its own plural forms. */
function baseKeys(tree: Tree): string[] {
  return [...new Set(leafKeys(tree).map((key) => key.replace(PLURAL_SUFFIX, "")))].sort();
}

/** Plural keys grouped by base key: "players.count" → ["few", "many", "one"]. */
function pluralForms(tree: Tree): Map<string, string[]> {
  const forms = new Map<string, string[]>();
  for (const key of leafKeys(tree)) {
    const match = key.match(PLURAL_SUFFIX);
    if (!match?.[1]) continue;
    const base = key.replace(PLURAL_SUFFIX, "");
    forms.set(base, [...(forms.get(base) ?? []), match[1]]);
  }
  return forms;
}

describe("locales", () => {
  it("lt.json and en.json have exactly the same keys", () => {
    expect(baseKeys(lt)).toEqual(baseKeys(en));
  });

  it("has no empty translations", () => {
    for (const [name, tree] of [
      ["lt", lt],
      ["en", en],
    ] as const) {
      const empty = leafKeys(tree).filter((key) => {
        const value = key
          .split(".")
          .reduce<string | Tree>((node, part) => (node as Tree)[part] ?? "", tree);
        return typeof value === "string" && value.trim() === "";
      });
      expect(empty, `empty values in ${name}.json`).toEqual([]);
    }
  });

  it("Lithuanian plurals have all three forms (_one, _few, _many)", () => {
    for (const [base, forms] of pluralForms(lt)) {
      for (const form of ["one", "few", "many"]) {
        expect(forms, `${base}_${form} in lt.json`).toContain(form);
      }
    }
  });

  it("English plurals have _one and _other", () => {
    for (const [base, forms] of pluralForms(en)) {
      for (const form of ["one", "other"]) {
        expect(forms, `${base}_${form} in en.json`).toContain(form);
      }
    }
  });

  it("has a translation for every Rust error code", () => {
    for (const code of ERROR_CODES) {
      expect(Object.keys(lt.errors)).toContain(code);
    }
  });
});
