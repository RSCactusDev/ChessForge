import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  commands,
  type Marathon,
  type MarathonId,
  type MarathonInput,
  type TournamentId,
} from "@/lib/bindings";

const listKey = ["marathons"] as const;
const marathonKey = (id: MarathonId) => ["marathons", id] as const;

export function useMarathons() {
  return useQuery({ queryKey: listKey, queryFn: () => commands.listMarathons() });
}

export function useMarathon(id: MarathonId) {
  return useQuery({ queryKey: marathonKey(id), queryFn: () => commands.getMarathon(id) });
}

/**
 * The combined standings. Fetched afresh whenever the page is shown, so results
 * entered in a stage in the meantime are counted.
 */
export function useMarathonStandings(id: MarathonId) {
  return useQuery({
    queryKey: [...marathonKey(id), "standings"],
    queryFn: () => commands.getMarathonStandings(id),
    refetchOnMount: "always",
  });
}

export function useDefaultPlacePoints() {
  return useQuery({
    queryKey: ["marathons", "defaultPlacePoints"],
    queryFn: () => commands.defaultMarathonPlacePoints(),
    staleTime: Number.POSITIVE_INFINITY,
  });
}

/** A change that returns the updated marathon: refreshes the list and that marathon. */
function useMarathonChange<A>(run: (arg: A) => Promise<Marathon>) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: run,
    onSuccess: (marathon) =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: listKey, exact: true }),
        queryClient.invalidateQueries({ queryKey: marathonKey(marathon.id) }),
      ]),
  });
}

export const useCreateMarathon = () =>
  useMarathonChange((input: MarathonInput) => commands.createMarathon(input));

export const useUpdateMarathon = (id: MarathonId) =>
  useMarathonChange((input: MarathonInput) => commands.updateMarathon(id, input));

export const useAddStage = (id: MarathonId) =>
  useMarathonChange((tournament: TournamentId) => commands.addMarathonStage(id, tournament));

export const useRemoveStage = (id: MarathonId) =>
  useMarathonChange((tournament: TournamentId) => commands.removeMarathonStage(id, tournament));

export function useDeleteMarathon(id: MarathonId) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => commands.deleteMarathon(id),
    onSuccess: () => {
      queryClient.removeQueries({ queryKey: marathonKey(id) });
      return queryClient.invalidateQueries({ queryKey: listKey, exact: true });
    },
  });
}
