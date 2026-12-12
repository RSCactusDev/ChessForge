import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  commands,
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
    onSuccess: () => queryClient.invalidateQueries({ queryKey: playersKey }),
  });
}

export function useDeletePlayer() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: PlayerId) => commands.deletePlayer(id),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: playersKey }),
  });
}
