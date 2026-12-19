import { Medal } from "@/components/print/Decor";
import { medalRank } from "@/components/print/template";
import type { PrintT } from "@/components/print/usePrintT";
import type { PrintPlayer_Serialize as PrintPlayer } from "@/lib/bindings";
import { displayName } from "@/lib/names";
import { formatPlace } from "@/lib/score";

export { isFinalSheet } from "./lib";

/** "3–4", with a medal before places 1–3 of final standings in the charming template. */
export function Place({
  place,
  placeTo,
  final,
  p,
}: {
  place: number;
  placeTo: number;
  final: boolean;
  p: PrintT;
}) {
  const rank = medalRank(p.template, place, final);
  return (
    <span className="whitespace-nowrap">
      {rank && <Medal rank={rank} />}
      {formatPlace(place, placeTo)}
    </span>
  );
}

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
