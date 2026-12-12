import type { GameResult } from "@/lib/bindings";

/** All results, in the order the picker shows them. */
export const RESULTS = [
  "whiteWin",
  "draw",
  "blackWin",
  "whiteForfeitWin",
  "blackForfeitWin",
  "doubleForfeit",
] as const satisfies readonly GameResult[];

/** Standard notation, the same in every language. */
export const NOTATION: Record<GameResult, string> = {
  whiteWin: "1-0",
  draw: "½-½",
  blackWin: "0-1",
  whiteForfeitWin: "+/-",
  blackForfeitWin: "-/+",
  doubleForfeit: "-/-",
};

/**
 * The result a key enters while a board is focused: `1` 1-0, `=` or `5` ½-½, `0` 0-1,
 * `+` +/-, `-` -/+. `null` clears the result; `undefined` means the key does nothing.
 */
export function resultForKey(key: string): GameResult | null | undefined {
  switch (key) {
    case "1":
      return "whiteWin";
    case "=":
    case "5":
      return "draw";
    case "0":
      return "blackWin";
    case "+":
      return "whiteForfeitWin";
    case "-":
      return "blackForfeitWin";
    case "Backspace":
    case "Delete":
      return null;
    default:
      return undefined;
  }
}
