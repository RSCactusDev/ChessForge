import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { commands, type PlayerId, type TournamentId } from "@/lib/bindings";
import type { StatisticsFilter } from "./lib";

const key = ["statistics"] as const;

/** The club's statistics. Always computed from the results, so fetched afresh when shown. */
export function useClubStatistics({ year, game }: StatisticsFilter) {
  return useQuery({
    queryKey: [...key, "club", year, game],
    queryFn: () => commands.getClubStatistics(year, game),
    refetchOnMount: "always",
    placeholderData: keepPreviousData,
  });
}

/** One player's statistics; `null` if none of their games count. */
export function usePlayerStatistics(player: PlayerId, { year, game }: StatisticsFilter) {
  return useQuery({
    queryKey: [...key, "player", player, year, game],
    queryFn: () => commands.getPlayerStatistics(player, year, game),
    refetchOnMount: "always",
  });
}

/** One tournament's statistics. */
export function useTournamentStatistics(tournament: TournamentId) {
  return useQuery({
    queryKey: [...key, "tournament", tournament],
    queryFn: () => commands.getTournamentStatistics(tournament),
    refetchOnMount: "always",
  });
}
