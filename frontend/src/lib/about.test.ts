import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { APP_VERSION } from "./about";

const root = new URL("../../../", import.meta.url);
const read = (path: string) => readFileSync(new URL(path, root), "utf8");

describe("app version", () => {
  it("is the same in package.json, Cargo.toml and tauri.conf.json", () => {
    const cargo = /^version = "([^"]+)"/m.exec(read("Cargo.toml"))?.[1];
    const tauri = JSON.parse(read("apps/desktop/tauri.conf.json")).version;
    expect(cargo).toBe(APP_VERSION);
    expect(tauri).toBe(APP_VERSION);
  });
});
