import { describe, expect, it } from "vitest";
import { safeFileName } from "@/features/tournaments/print/lib";
import { baseName } from "./ExportTrfButton";

describe("TRF file names", () => {
  it("uses the tournament name with a .trf extension", () => {
    expect(safeFileName(["Vilniaus žiemos taurė"], "trf")).toBe("Vilniaus žiemos taurė.trf");
    expect(safeFileName(["Open: A/B"], "trf")).toBe("Open- A-B.trf");
    expect(safeFileName([" "], "trf")).toBe("ChessForge.trf");
  });

  it("shows only the file's own name after saving", () => {
    expect(baseName("/Users/arbiter/Documents/Taurė.trf")).toBe("Taurė.trf");
    expect(baseName("C:\\Turnyrai\\Taurė.trf")).toBe("Taurė.trf");
    expect(baseName("Taurė.trf")).toBe("Taurė.trf");
  });
});
