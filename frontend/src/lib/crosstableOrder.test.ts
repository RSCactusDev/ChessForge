import { describe, expect, it } from "vitest";
import { orderCrosstable } from "./crosstableOrder";

// Three players in ranking order, with start numbers 5, 1 and 3.
// cells[c] = the score against column c; Swiss rounds name opponents by row label.
const rows = [
  { name: "A", start: 5, cells: ["–", "A-B", "A-C"], rounds: [{ opponent: 2 }, { opponent: 3 }] },
  {
    name: "B",
    start: 1,
    cells: ["B-A", "–", "B-C"],
    rounds: [{ opponent: 1 }, { opponent: null }],
  },
  { name: "C", start: 3, cells: ["C-A", "C-B", "–"], rounds: [{ opponent: 3 }, { opponent: 1 }] },
];
const start = (r: (typeof rows)[number]) => r.start;

describe("crosstable order", () => {
  it("keeps the ranking order, numbered 1, 2, 3", () => {
    const { rows: out, labels } = orderCrosstable(rows, start, "place");
    expect(out.map((r) => r.name)).toEqual(["A", "B", "C"]);
    expect(labels).toEqual([1, 2, 3]);
  });

  it("sorts by start number, moving columns and Swiss opponent numbers with the rows", () => {
    const { rows: out, labels } = orderCrosstable(rows, start, "startNumber");
    expect(out.map((r) => r.name)).toEqual(["B", "C", "A"]);
    expect(labels).toEqual([1, 3, 5]);
    // Columns follow the rows: B's row is now against B, C, A.
    expect(out[0]?.cells).toEqual(["–", "B-C", "B-A"]);
    expect(out[2]?.cells).toEqual(["A-B", "A-C", "–"]);
    // The diagonal stays on the diagonal.
    out.forEach((r, i) => {
      expect(r.cells[i]).toBe("–");
    });
    // Opponents are named by their start number now: A met B (1) and C (3).
    expect(out[2]?.rounds).toEqual([{ opponent: 1 }, { opponent: 3 }]);
    expect(out[0]?.rounds).toEqual([{ opponent: 5 }, { opponent: null }]);
  });

  it("puts players without a start number last, in ranking order", () => {
    const missing = rows.map((r, i) => ({ ...r, start: i === 0 ? null : r.start }));
    const { rows: out, labels } = orderCrosstable(missing, (r) => r.start, "startNumber");
    expect(out.map((r) => r.name)).toEqual(["B", "C", "A"]);
    expect(labels).toEqual([1, 3, 4]);
  });
});
