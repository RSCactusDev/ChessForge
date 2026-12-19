import { keepPreviousData, useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Channel } from "@tauri-apps/api/core";
import {
  commands,
  type FideImportProgress,
  type FideLink,
  type PlayerId,
  type PlayerInput_Deserialize as PlayerInput,
} from "@/lib/bindings";

const playersKey = ["players"] as const;

export function usePlayers() {
  return useQuery({ queryKey: playersKey, queryFn: () => commands.listPlayers() });
}

/** Creates a player, or updates one when `id` is given. */
export function useSavePlayer() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, input }: { id: PlayerId | null; input: PlayerInput }) =>
      id === null ? commands.createPlayer(input) : commands.updatePlayer(id, input),
    // Draft tournaments follow the player list, so their entries change too.
    onSuccess: () => queryClient.invalidateQueries(),
  });
}

export function useDeletePlayer() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: PlayerId) => commands.deletePlayer(id),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: playersKey }),
  });
}

const fideInfoKey = ["fideList", "info"] as const;

/** The imported FIDE rating list, or `null` if none yet. */
export function useFideListInfo() {
  return useQuery({ queryKey: fideInfoKey, queryFn: () => commands.getFideListInfo() });
}

/** Searches start from this many characters (a FIDE ID or a name). */
export const FIDE_SEARCH_MIN = 2;

/** FIDE list players matching `query` (already debounced by the caller). */
export function useFideSearch(query: string) {
  const q = query.trim();
  return useQuery({
    queryKey: ["fideList", "search", q],
    queryFn: () => commands.searchFideList(q),
    enabled: q.length >= FIDE_SEARCH_MIN,
    placeholderData: keepPreviousData,
  });
}

/** Imports a FIDE list file, reporting progress (0 to 1) as it reads. */
export function useImportFideList(onProgress: (fraction: number) => void) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (path: string) => {
      const channel = new Channel<FideImportProgress>();
      channel.onmessage = ({ read, total }) => onProgress(total > 0 ? read / total : 1);
      return commands.importFideList(path, channel);
    },
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ["fideList"] }),
  });
}

const ratingUpdatesKey = ["fideList", "ratingUpdates"] as const;

/** What updating ratings from the FIDE list would change (only while `enabled`). */
export function useRatingUpdates(enabled: boolean) {
  return useQuery({
    queryKey: ratingUpdatesKey,
    queryFn: () => commands.previewFideRatingUpdates(),
    enabled,
  });
}

/** Links players without a FIDE ID to the list entries picked for them. */
export function useLinkFidePlayers() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (links: FideLink[]) => commands.linkFidePlayers(links),
    onSuccess: () => queryClient.invalidateQueries(),
  });
}

/** Sets the chosen players' ratings to the FIDE list's. */
export function useApplyRatingUpdates() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (players: PlayerId[]) => commands.applyFideRatingUpdates(players),
    onSuccess: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: playersKey }),
        queryClient.invalidateQueries({ queryKey: ratingUpdatesKey }),
      ]),
  });
}
