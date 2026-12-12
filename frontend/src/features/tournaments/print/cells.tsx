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

export { num, td, th } from "@/components/print/cells";
