import {
  keepPreviousData,
  useMutation,
  useQueries,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query";
import {
  type Absence,
  type Color,
  commands,
  type EventGroup,
  type EventId,
  type GameKind,
  type GameResult,
  type PlayerId,
  type SeedingRequest,
  type SettingsInput_Deserialize as SettingsInput,
  type TournamentDetails_Serialize as Tournament,
  type TournamentId,
  type TournamentPlayerId,
  type WithdrawalTreatment,
} from "@/lib/bindings";
import { drawStartPosition, isStartPosition } from "@/lib/chessPieces";
import type { Category } from "./category";

const listKey = ["tournaments"] as const;
const tournamentKey = (id: TournamentId) => ["tournaments", id] as const;
const roundsKey = (id: TournamentId) => ["tournaments", id, "rounds"] as const;
const roundKey = (id: TournamentId, round: number) => [...roundsKey(id), round] as const;

export function useTournaments() {
  return useQuery({ queryKey: listKey, queryFn: () => commands.listTournaments() });
}

export function useTournament(id: TournamentId) {
  return useQuery({ queryKey: tournamentKey(id), queryFn: () => commands.getTournament(id) });
}

/** How many rounds each tournament has paired, once loaded. */
export function usePairedRounds(ids: readonly TournamentId[]): Map<TournamentId, number> {
  const results = useQueries({
    queries: ids.map((id) => ({
      queryKey: tournamentKey(id),
      queryFn: () => commands.getTournament(id),
    })),
  });
  return new Map(results.flatMap(({ data }) => (data ? [[data.id, data.rounds.length]] : [])));
}

export function useRound(id: TournamentId, round: number) {
  return useQuery({
    queryKey: roundKey(id, round),
    queryFn: () => commands.getRound(id, round),
  });
}

/** Crosstable (with standings) after a closed round; `null` = the last closed round. */
export function useCrosstable(id: TournamentId, afterRound: number | null, enabled = true) {
  return useQuery({
    // Under the rounds key, so result changes refresh it.
    queryKey: [...roundsKey(id), "crosstable", afterRound],
    queryFn: () => commands.getCrosstable(id, afterRound),
    enabled,
  });
}

/** Places among the players of one category (city, age, women/men). */
export function useCategoryStandings(
  id: TournamentId,
  afterRound: number | null,
  category: Category,
  enabled: boolean,
) {
  return useQuery({
    // Under the rounds key, so result changes refresh it.
    queryKey: [...roundsKey(id), "category", afterRound, category],
    queryFn: () => commands.getCategoryStandings(id, afterRound, category),
    enabled,
    // No flicker while an age is being typed.
    placeholderData: keepPreviousData,
  });
}

/** Each player's colors in every paired round, runs of three or more flagged. */
export function useColorHistory(id: TournamentId) {
  return useQuery({
    // Under the rounds key: pairing a round or swapping colors refreshes it.
    queryKey: [...roundsKey(id), "colors"],
    queryFn: () => commands.getColorHistory(id),
  });
}

/** Rating calculations after a closed round; `null` = the last closed round. */
export function useRatingReports(id: TournamentId, afterRound: number | null, enabled = true) {
  return useQuery({
    queryKey: [...roundsKey(id), "ratings", afterRound],
    queryFn: () => commands.getRatingReports(id, afterRound),
    enabled,
  });
}

// ---- Print data (`round`: the round for pairings and slips; counted up to, null = latest, otherwise) ----

export function usePrintPairings(id: TournamentId, round: number) {
  return useQuery({
    queryKey: [...roundsKey(id), "print", "pairings", round],
    queryFn: () => commands.printPairings(id, round),
  });
}

export function usePrintSlips(id: TournamentId, round: number) {
  return useQuery({
    queryKey: [...roundsKey(id), "print", "slips", round],
    queryFn: () => commands.printResultSlips(id, round),
  });
}

export function usePrintStandings(
  id: TournamentId,
  afterRound: number | null,
  category: Category | null = null,
  enabled = true,
) {
  return useQuery({
    queryKey: [...roundsKey(id), "print", "standings", afterRound, category],
    queryFn: () => commands.printStandings(id, afterRound, category),
    enabled,
  });
}

export function usePrintPlayerList(id: TournamentId, enabled = true) {
  return useQuery({
    queryKey: [...roundsKey(id), "print", "playerList"],
    queryFn: () => commands.printPlayerList(id),
    enabled,
  });
}

export function usePrintAllPairings(id: TournamentId, upTo: number | null, enabled = true) {
  return useQuery({
    queryKey: [...roundsKey(id), "print", "allPairings", upTo],
    queryFn: () => commands.printAllPairings(id, upTo),
    enabled,
  });
}

export function usePrintColors(id: TournamentId, enabled = true) {
  return useQuery({
    queryKey: [...roundsKey(id), "print", "colors"],
    queryFn: () => commands.printColors(id),
    enabled,
  });
}

export function usePrintCrosstable(id: TournamentId, afterRound: number | null, enabled = true) {
  return useQuery({
    queryKey: [...roundsKey(id), "print", "crosstable", afterRound],
    queryFn: () => commands.printCrosstable(id, afterRound),
    enabled,
  });
}

export function useWithdrawalSuggestion(id: TournamentId, player: TournamentPlayerId | null) {
  return useQuery({
    queryKey: [...tournamentKey(id), "withdrawalSuggestion", player],
    queryFn: () => commands.suggestWithdrawalTreatment(id, player ?? 0),
    enabled: player !== null,
    gcTime: 0,
  });
}

/** A change that returns the updated tournament: cache it and refresh the list. */
function useTournamentChange<A>(run: (args: A) => Promise<Tournament>) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: run,
    onSuccess: (tournament) => {
      queryClient.setQueryData(tournamentKey(tournament.id), tournament);
      void queryClient.invalidateQueries({ queryKey: listKey, exact: true });
      void queryClient.invalidateQueries({ queryKey: roundsKey(tournament.id) });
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

/** Back to a draft while no round is closed; the open round's pairings are deleted. */
export const useUndoStartTournament = (id: TournamentId) =>
  useTournamentChange((_: undefined) => commands.undoStartTournament(id));

export function useDeleteTournament() {
  const queryClient = useQueryClient();
  return useMutation({
    /** `confirmedStarted`: the second confirmation, needed once the tournament has started. */
    mutationFn: ({ id, confirmedStarted }: { id: TournamentId; confirmedStarted: boolean }) =>
      commands.deleteTournament(id, confirmedStarted),
    onSuccess: (_, { id }) => {
      queryClient.removeQueries({ queryKey: tournamentKey(id) });
      void queryClient.invalidateQueries({ queryKey: listKey, exact: true });
      void queryClient.invalidateQueries({ queryKey: eventsKey });
    },
  });
}

/** `lot`: a color drawn by lot (`drawLot` in swiss.ts), used for round 1 of a Swiss when the
 * settings say to draw. */
export const usePairNextRound = (id: TournamentId) =>
  useTournamentChange(({ absences, lot }: { absences: Absence[]; lot: Color }) =>
    // The drawn position is used only by a Chess960 tournament with a new one each round.
    commands.pairNextRound(id, absences, lot, drawStartPosition()),
  );

/** Chess960: changes a round's starting position (until its first result). */
export const useSetStartPosition = (id: TournamentId, round: number) =>
  useTournamentChange((position: number) => commands.setStartPosition(id, round, position));

/** The pieces of a Chess960 position; nothing for a number that isn't one. */
export function useStartPosition(number: number) {
  return useQuery({
    queryKey: ["startPosition", number],
    queryFn: () => commands.getStartPosition(number),
    enabled: isStartPosition(number),
    staleTime: Number.POSITIVE_INFINITY,
    placeholderData: keepPreviousData,
  });
}

export const useMoveBoard = (id: TournamentId, round: number) =>
  useTournamentChange(({ from, to }: { from: number; to: number }) =>
    commands.moveBoard(id, round, from, to),
  );

export const useSwapColors = (id: TournamentId, round: number) =>
  useTournamentChange((board: number) => commands.swapColors(id, round, board));

export const usePublishRound = (id: TournamentId, round: number) =>
  useTournamentChange((_: undefined) => commands.publishRound(id, round));

export const useSetResult = (id: TournamentId, round: number) =>
  useTournamentChange(({ board, result }: { board: number; result: GameResult | null }) =>
    commands.setResult(id, round, board, result),
  );

export const useSetGameKind = (id: TournamentId, round: number) =>
  useTournamentChange(({ board, kind }: { board: number; kind: GameKind }) =>
    commands.setGameKind(id, round, board, kind),
  );

export const useSetRoundGameKind = (id: TournamentId, round: number) =>
  useTournamentChange((kind: GameKind) => commands.setRoundGameKind(id, round, kind));

export const useCloseRound = (id: TournamentId, round: number) =>
  useTournamentChange((_: undefined) => commands.closeRound(id, round));

export const useCorrectResult = (id: TournamentId, round: number) =>
  useTournamentChange(
    ({ board, corrected, reason }: { board: number; corrected: GameResult; reason: string }) =>
      commands.correctResult(id, round, board, corrected, reason),
  );

export const useWithdrawPlayer = (id: TournamentId) =>
  useTournamentChange(
    ({ player, treatment }: { player: TournamentPlayerId; treatment: WithdrawalTreatment }) =>
      commands.withdrawPlayer(id, player, treatment),
  );

export const useSetKFactor = (id: TournamentId) =>
  useTournamentChange(
    ({ player, kFactor }: { player: TournamentPlayerId; kFactor: number | null }) =>
      commands.setKFactor(id, player, kFactor),
  );

/** Writes the tournament's TRF file to `path` (chosen in the save dialog). */
export function useExportTrf() {
  return useMutation({
    mutationFn: ({ id, path }: { id: TournamentId; path: string }) => commands.exportTrf(id, path),
  });
}

const eventsKey = ["events"] as const;

/** Every tournament with groups. */
export function useEvents() {
  return useQuery({ queryKey: eventsKey, queryFn: () => commands.listEvents() });
}

/** The tournament with groups that `id` is a group of, or `null`. */
export function useTournamentEvent(id: TournamentId) {
  return useQuery({
    queryKey: [...eventsKey, "of", id],
    queryFn: () => commands.tournamentEvent(id),
  });
}

/** Joining, renaming, adding and separating change names everywhere. */
function useEventChange<A, R>(fn: (args: A) => Promise<R>) {
  const queryClient = useQueryClient();
  return useMutation({ mutationFn: fn, onSuccess: () => queryClient.invalidateQueries() });
}

export function useJoinTournaments() {
  return useEventChange(({ name, groups }: { name: string; groups: EventGroup[] }) =>
    commands.joinTournaments(name, groups),
  );
}

export function useSplitIntoGroups() {
  return useEventChange(
    ({
      name,
      tournament,
      thisGroup,
      newGroup,
    }: {
      name: string;
      tournament: TournamentId;
      thisGroup: string;
      newGroup: string;
    }) => commands.splitIntoGroups(name, tournament, thisGroup, newGroup),
  );
}

export function useUpdateEvent() {
  return useEventChange(
    ({ id, name, groups }: { id: EventId; name: string; groups: EventGroup[] }) =>
      commands.updateEvent(id, name, groups),
  );
}

export function useAddEventGroup() {
  return useEventChange(({ id, name, like }: { id: EventId; name: string; like: TournamentId }) =>
    commands.addEventGroup(id, name, like),
  );
}

export function useRemoveEventGroup() {
  return useEventChange(({ id, tournament }: { id: EventId; tournament: TournamentId }) =>
    commands.removeEventGroup(id, tournament),
  );
}

export function useSeparateEvent() {
  return useEventChange((id: EventId) => commands.separateEvent(id));
}
