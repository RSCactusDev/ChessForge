import type { RoundColor } from "@/lib/bindings";
import { colorSymbol } from "../standings";

/**
 * A round's color in the colors table. White and Black are drawn as circles of
 * the same size: the ○ ● characters come from different fonts on Windows, where
 * ● is much smaller. The rest (+ ½ 0 –) are plain text.
 */
export function ColorMark({ color }: { color: RoundColor }) {
  if (color === "white" || color === "black") {
    return (
      <span
        role="img"
        aria-label={colorSymbol(color)}
        className={
          color === "white"
            ? "inline-block size-[0.7em] rounded-full border-[0.1em] border-current align-[-0.05em]"
            : "inline-block size-[0.7em] rounded-full border-[0.1em] border-current bg-current align-[-0.05em]"
        }
      />
    );
  }
  return <>{colorSymbol(color)}</>;
}
