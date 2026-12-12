import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { commands, type TournamentId } from "@/lib/bindings";

const key = ["localRatings"] as const;

/**
 * Every player's local ratings. Always recalculated from the tournaments, so it is
 * fetched afresh whenever shown.
 */
export function useLocalRatings() {
  return useQuery({
    queryKey: key,
    queryFn: () => commands.getLocalRatings(),
    refetchOnMount: "always",
  });
}

/** One tournament's local rating calculation (`enabled` only while it's shown). */
export function useLocalRatingReports(id: TournamentId, enabled: boolean) {
  return useQuery({
    queryKey: [...key, "tournament", id],
    queryFn: () => commands.getLocalRatingReports(id),
    enabled,
    refetchOnMount: "always",
  });
}

export function useLocalStartRating() {
  return useQuery({
    queryKey: [...key, "start"],
    queryFn: () => commands.getLocalStartRating(),
  });
}

export function useSetLocalStartRating() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (rating: number) => commands.setLocalStartRating(rating),
    // Every local rating may change.
    onSuccess: () => queryClient.invalidateQueries({ queryKey: key }),
  });
}
