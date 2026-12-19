/** How crosstable rows (and the grid's columns) are ordered. */
export type CrosstableOrder = "place" | "startNumber";

type Row = {
  /** One cell per column, in the same order as the rows. */
  cells: readonly unknown[];
  /** Swiss cells: `opponent` is the opponent's row label. */
  rounds: readonly { opponent: number | null }[];
};

/**
 * The crosstable's rows in `order`, with the number each row is labelled by.
 *
 * Rows come in ranking order, labelled 1, 2, 3… By start number, rows are sorted
 * by start number and labelled with it (players whose games were annulled aren't
 * in the table, so numbers may skip); grid columns and Swiss opponent numbers
 * follow the new order.
 */
export function orderCrosstable<R extends Row>(
  rows: readonly R[],
  startNumber: (row: R) => number | null,
  order: CrosstableOrder,
): { rows: R[]; labels: number[] } {
  if (order === "place") return { rows: [...rows], labels: rows.map((_, i) => i + 1) };
  const perm = rows
    .map((row, i) => ({ i, n: startNumber(row) ?? Number.POSITIVE_INFINITY }))
    .sort((a, b) => a.n - b.n || a.i - b.i)
    .map((x) => x.i);
  // Rows without a start number (not expected once started) continue after the highest.
  let next = Math.max(0, ...rows.map((r) => startNumber(r) ?? 0));
  const labels = perm.map((old) => startNumber(rows[old] as R) ?? ++next);
  // Old row index → its label in the new order.
  const labelOf = new Map(perm.map((old, k) => [old, labels[k] as number]));
  const reordered = perm.map((old) => {
    const row = rows[old] as R;
    return {
      ...row,
      cells: perm.map((c) => row.cells[c]),
      rounds: row.rounds.map((cell) =>
        cell.opponent === null
          ? cell
          : { ...cell, opponent: labelOf.get(cell.opponent - 1) ?? null },
      ),
    } as R;
  });
  return { rows: reordered, labels };
}
