import { useTranslation } from "react-i18next";
import { Link } from "react-router";
import type { Event, TournamentId } from "@/lib/bindings";
import { cn } from "@/lib/utils";
import { groupRoundPath } from "../groups";
import { usePairedRounds, useTournamentEvent } from "../queries";

type Props = {
  event: Event;
  current: TournamentId;
  /** Where a tab leads, so switching groups keeps the same kind of page. */
  to: (tournament: TournamentId) => string;
};

/** One tab per group of a tournament with groups. */
export function GroupTabs({ event, current, to }: Props) {
  const { t } = useTranslation();
  return (
    <nav aria-label={t("groups.tabs")} className="flex flex-wrap gap-1 border-b">
      {event.groups.map((g) => {
        const active = g.tournament === current;
        return (
          <Link
            key={g.tournament}
            to={to(g.tournament)}
            aria-current={active ? "page" : undefined}
            className={cn(
              "-mb-px rounded-t-md border border-transparent px-4 py-2 font-medium text-sm",
              active
                ? "border-border bg-muted text-foreground"
                : "text-muted-foreground hover:text-foreground",
            )}
          >
            {g.name}
          </Link>
        );
      })}
    </nav>
  );
}

/** The group tabs for a tournament page, if the tournament is a group. */
export function TournamentGroupTabs({
  id,
  to,
}: {
  id: TournamentId;
  to: (tournament: TournamentId) => string;
}) {
  const event = useTournamentEvent(id).data;
  return event ? <GroupTabs event={event} current={id} to={to} /> : null;
}

/** The group tabs for a round page: each leads to the same round of its group. */
export function RoundGroupTabs({ id, round }: { id: TournamentId; round: number }) {
  const event = useTournamentEvent(id).data;
  const paired = usePairedRounds(event?.groups.map((g) => g.tournament) ?? []);
  return event ? (
    <GroupTabs
      event={event}
      current={id}
      to={(other) => groupRoundPath(other, round, paired.get(other) ?? 0)}
    />
  ) : null;
}
