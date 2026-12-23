import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  commands,
  type EntryNameDifference,
  type EntryRef,
  type PlayerId,
  type TournamentId,
} from "./bindings";

const key = ["entryNames"] as const;

/**
 * Tournament entries whose name, city, club, birth year or sex differ from the player list, for one player, one
 * tournament or all. Mostly started or finished tournaments: drafts follow the
 * list on every player edit.
 */
export function useEntryNameDifferences(
  player: PlayerId | null,
  tournament: TournamentId | null,
  enabled = true,
) {
  return useQuery({
    queryKey: [...key, player, tournament],
    queryFn: () => commands.entryNameDifferences(player, tournament),
    enabled,
  });
}

/** The same, fetched once (e.g. right after renaming a player). */
export function fetchEntryNameDifferences(player: PlayerId): Promise<EntryNameDifference[]> {
  return commands.entryNameDifferences(player, null);
}

export function entryRef(d: EntryNameDifference): EntryRef {
  return { tournament: d.tournament, player: d.player };
}

/** Takes the player list's details into the chosen entries. */
export function useSyncEntryNames() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (entries: EntryRef[]) => commands.syncEntryNames(entries),
    // Names show everywhere: tournaments, standings, marathons, ratings.
    onSuccess: () => queryClient.invalidateQueries(),
  });
}
