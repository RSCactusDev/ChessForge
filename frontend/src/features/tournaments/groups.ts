import type {
  Event,
  TournamentId,
  TournamentStatus,
  TournamentSummary_Serialize as TournamentSummary,
} from "@/lib/bindings";

/**
 * Suggests the shared name and the group names for joining tournaments, from
 * their names: "Cup (Adults)" and "Cup (Children)" give "Cup" with "Adults" and
 * "Children"; otherwise the words they share at the start, with the rest as
 * group names.
 */
export function suggestGroups(names: readonly string[]): { event: string; groups: string[] } {
  const bracketed = names.map((n) => /^(.*?)\s*\(([^()]+)\)\s*$/.exec(n.trim()));
  const bases = bracketed.map((m) => m?.[1]?.trim());
  const first = bases[0];
  if (first && bases.every((b) => b === first)) {
    return { event: first, groups: bracketed.map((m) => m?.[2]?.trim() ?? "") };
  }
  const words = names.map((n) => n.trim().split(/\s+/));
  const shortest = Math.min(...words.map((w) => w.length));
  let shared = 0;
  while (shared < shortest && words.every((w) => w[shared] === words[0]?.[shared])) shared++;
  // Keep at least one word for each group's own name.
  if (shared === shortest) shared--;
  const tidy = (s: string) => s.replace(/^[\s\-–—:,(]+|[\s\-–—:,(]+$/g, "").replace(/\)$/, "");
  const event = tidy((words[0] ?? []).slice(0, Math.max(0, shared)).join(" "));
  return {
    event,
    groups: words.map((w, i) =>
      event ? tidy(w.slice(shared).join(" ")) : (names[i] ?? "").trim(),
    ),
  };
}

/**
 * Where a group's tab leads from a round page: the same round of that group; its
 * latest round if it isn't that far yet; its tournament page if it has no rounds
 * (or they aren't loaded yet).
 */
export function groupRoundPath(id: TournamentId, round: number, pairedRounds: number): string {
  const target = Math.min(round, pairedRounds);
  return target >= 1 ? `/tournaments/${id}/rounds/${target}` : `/tournaments/${id}`;
}

/** A row of the tournament list: a tournament, or a tournament with groups. */
export type TournamentRow =
  | { kind: "tournament"; tournament: TournamentSummary }
  | {
      kind: "event";
      event: Event;
      /** The groups' tournaments, in tab order. */
      groups: TournamentSummary[];
      startDate: string;
      endDate: string;
      place: string | null;
      playerCount: number;
      status: TournamentStatus;
    };

/** An event's status: finished when all groups are, a draft when all are, else in progress. */
export function eventStatus(statuses: readonly TournamentStatus[]): TournamentStatus {
  if (statuses.every((s) => s === "finished")) return "finished";
  if (statuses.every((s) => s === "draft")) return "draft";
  return "started";
}

/**
 * The list with each tournament with groups folded into one row, placed where
 * its first group appears (the list is newest first).
 */
export function tournamentRows(
  tournaments: readonly TournamentSummary[],
  events: readonly Event[],
): TournamentRow[] {
  const eventOf = new Map<TournamentId, Event>();
  for (const e of events) for (const g of e.groups) eventOf.set(g.tournament, e);
  const byId = new Map(tournaments.map((t) => [t.id, t]));
  const rows: TournamentRow[] = [];
  const shown = new Set<number>();
  for (const t of tournaments) {
    const event = eventOf.get(t.id);
    if (!event) {
      rows.push({ kind: "tournament", tournament: t });
      continue;
    }
    if (shown.has(event.id)) continue;
    shown.add(event.id);
    const groups = event.groups
      .map((g) => byId.get(g.tournament))
      .filter((g): g is TournamentSummary => g !== undefined);
    if (groups.length === 0) continue;
    const places = [...new Set(groups.map((g) => g.place).filter((p) => p))];
    rows.push({
      kind: "event",
      event,
      groups,
      // ISO dates sort as text.
      startDate: groups.map((g) => g.startDate).sort()[0] ?? "",
      endDate:
        groups
          .map((g) => g.endDate)
          .sort()
          .at(-1) ?? "",
      place: places.length === 1 ? (places[0] ?? null) : null,
      playerCount: groups.reduce((sum, g) => sum + g.playerCount, 0),
      status: eventStatus(groups.map((g) => g.status)),
    });
  }
  return rows;
}

/** The Tournaments page filters: a status ("all" = any) and a date range (ISO, "" = open). */
export type RowFilter = {
  status: TournamentStatus | "all";
  from: string;
  to: string;
};

export const NO_FILTER: RowFilter = { status: "all", from: "", to: "" };

/** The rows with the status, held at least partly between `from` and `to`. */
export function filterRows(rows: readonly TournamentRow[], filter: RowFilter): TournamentRow[] {
  return rows.filter((row) => {
    const [status, start, end] =
      row.kind === "tournament"
        ? [row.tournament.status, row.tournament.startDate, row.tournament.endDate]
        : [row.status, row.startDate, row.endDate];
    // ISO dates compare as text.
    return (
      (filter.status === "all" || status === filter.status) &&
      (filter.from === "" || end >= filter.from) &&
      (filter.to === "" || start <= filter.to)
    );
  });
}
