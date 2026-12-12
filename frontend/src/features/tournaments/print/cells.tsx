import type { PrintPlayer_Serialize as PrintPlayer } from "@/lib/bindings";
import { displayName } from "@/lib/names";

/** "GM Surname, First name" as printed. */
export function PlayerName({ player }: { player: PrintPlayer }) {
  return (
    <>
      {player.title && <span className="mr-1 font-semibold">{player.title}</span>}
      {displayName(player)}
    </>
  );
}

export const th = "border-black border-b px-1.5 py-1 text-left font-semibold";
export const td = "border-gray-400 border-b px-1.5 py-0.5 align-top";
export const num = "text-right tabular-nums";
