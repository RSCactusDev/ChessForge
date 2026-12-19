import type { Title } from "@/lib/bindings";
import { displayName } from "@/lib/names";

type Props = {
  player: { surname: string; firstName: string; title?: Title | null };
  /** FIDE titles are chess titles: off in checkers tournaments. */
  showTitle?: boolean;
};

/** "WFM Žemaitytė, Ūla": the title (if any) right before the name. */
export function PlayerName({ player, showTitle = true }: Props) {
  return (
    <>
      {showTitle && player.title && (
        <span className="mr-1 font-semibold text-muted-foreground">{player.title}</span>
      )}
      {displayName(player)}
    </>
  );
}
