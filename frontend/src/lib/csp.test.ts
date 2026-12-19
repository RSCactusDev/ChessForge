import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";

// The policy only applies to installed builds (not `cargo tauri dev`), so a
// missing source breaks a release while everything works in development.
const config = JSON.parse(
  readFileSync(resolve(process.cwd(), "../apps/desktop/tauri.conf.json"), "utf8"),
);
const csp: string = config.app.security.csp;
const directive = (name: string) =>
  csp
    .split(";")
    .map((d) => d.trim().split(/\s+/))
    .find(([n]) => n === name)
    ?.slice(1) ?? [];

describe("content security policy", () => {
  it("lets the PDF layout engine load and compile its WebAssembly", () => {
    // react-pdf's layout engine (yoga) is WebAssembly inlined as a data: URL.
    expect(directive("script-src")).toContain("'wasm-unsafe-eval'");
    expect(directive("connect-src")).toContain("data:");
  });

  it("allows Tauri's IPC and keeps scripts to the app's own", () => {
    expect(directive("connect-src")).toEqual(
      expect.arrayContaining(["ipc:", "http://ipc.localhost"]),
    );
    expect(directive("script-src")).not.toContain("'unsafe-eval'");
    expect(directive("script-src")).not.toContain("'unsafe-inline'");
  });
});
