import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  commands,
  type PlayerId,
  type SeedingRequest,
  type SettingsInput_Deserialize as SettingsInput,
  type Tournament_Serialize as Tournament,
  type TournamentId,
  type TournamentPlayerId,
} from "@/lib/bindings";

const listKey = ["tournaments"] as const;
const tournamentKey = (id: TournamentId) => ["tournaments", id] as const;

export function useTournaments() {
  return useQuery({ queryKey: listKey, queryFn: () => commands.listTournaments() });
}

export function useTournament(id: TournamentId) {
  return useQuery({ queryKey: tournamentKey(id), queryFn: () => commands.getTournament(id) });
}

/** A change that returns the updated tournament: cache it and refresh the list. */
function useTournamentChange<A>(run: (args: A) => Promise<Tournament>) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: run,
    onSuccess: (tournament) => {
      queryClient.setQueryData(tournamentKey(tournament.id), tournament);
      void queryClient.invalidateQueries({ queryKey: listKey, exact: true });
    },
  });
}

export const useCreateTournament = () =>
  useTournamentChange((input: SettingsInput) => commands.createTournament(input));

export const useUpdateSettings = (id: TournamentId) =>
  useTournamentChange((input: SettingsInput) => commands.updateTournamentSettings(id, input));

export const useAddPlayers = (id: TournamentId) =>
  useTournamentChange((players: PlayerId[]) => commands.addTournamentPlayers(id, players));

export const useRemovePlayer = (id: TournamentId) =>
  useTournamentChange((player: TournamentPlayerId) => commands.removeTournamentPlayer(id, player));

export const useAssignStartNumbers = (id: TournamentId) =>
  useTournamentChange((request: SeedingRequest) => commands.assignStartNumbers(id, request));

export const useStartTournament = (id: TournamentId) =>
  useTournamentChange((_: undefined) => commands.startTournament(id));

export function useDeleteTournament() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: TournamentId) => commands.deleteTournament(id),
    onSuccess: (_, id) => {
      queryClient.removeQueries({ queryKey: tournamentKey(id) });
      void queryClient.invalidateQueries({ queryKey: listKey, exact: true });
    },
  });
}
