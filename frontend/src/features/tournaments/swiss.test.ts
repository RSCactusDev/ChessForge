import { describe, expect, it } from "vitest";
import type { TournamentDetails_Serialize as Tournament } from "@/lib/bindings";
import { defaultSettingsForm, settingsFormSchema, toSettingsInput } from "./schemas";
import {
  absencesOf,
  drawLot,
  halfByeBlocked,
  halfByesUsed,
  playersToPair,
  recommendedMaxRounds,
  tooManySwissRounds,
  withdrawnBy,
} from "./swiss";

const player = (id: number) =>
  ({ id, startNumber: id, surname: `P${id}`, firstName: "A" }) as Tournament["players"][number];

/** A 6-player Swiss of 5 rounds: 1 ½-point bye each, none in the last 2 rounds. */
function swiss(overrides: Partial<Tournament> = {}): Tournament {
  return {
    id: 1,
    settings: {
      pairingSystem: "swissDutch",
      swiss: { rounds: 5, firstColor: "lot", maxHalfByes: 1, noHalfByesLast: 2 },
    },
    status: "started",
    players: [6, 2, 4, 1, 5, 3].map(player),
    rounds: [],
    withdrawals: [],
    firstColor: null,
    roundCount: 5,
    nextRound: 1,
    ...overrides,
  } as unknown as Tournament;
}

const round = (number: number, absences: { player: number; kind: string }[]) =>
  ({ number, status: "closed", games: [], bye: null, absences, corrections: [] }) as never;

describe("drawing lots", () => {
  it("gives White or Black", () => {
    expect(drawLot(() => 0)).toBe("white");
    expect(drawLot(() => 0.49)).toBe("white");
    expect(drawLot(() => 0.5)).toBe("black");
    expect(["white", "black"]).toContain(drawLot());
  });
});

describe("players to pair", () => {
  it("lists everyone by start number, without withdrawn players", () => {
    const t = swiss({ withdrawals: [{ player: 4, treatment: "forfeitRemaining", fromRound: 3 }] });
    expect(playersToPair(t, 2).map((p) => p.id)).toEqual([1, 2, 3, 4, 5, 6]);
    expect(withdrawnBy(t, 4, 3)).toBe(true);
    expect(playersToPair(t, 3).map((p) => p.id)).toEqual([1, 2, 3, 5, 6]);
  });
});

describe("½-point byes", () => {
  it("are blocked in the last rounds and over the limit", () => {
    const t = swiss({
      rounds: [
        round(1, [
          { player: 2, kind: "halfPointBye" },
          { player: 3, kind: "zeroPointBye" },
        ]),
      ],
    });
    expect(halfByesUsed(t, 2)).toBe(1);
    expect(halfByesUsed(t, 3)).toBe(0);
    expect(halfByeBlocked(t, 2, 2)).toBe("limit");
    // Absences (0 points) don't use up the allowance.
    expect(halfByeBlocked(t, 2, 3)).toBeNull();
    // Rounds 4 and 5 are the last two.
    expect(halfByeBlocked(t, 3, 3)).toBeNull();
    expect(halfByeBlocked(t, 4, 3)).toBe("lastRounds");
  });

  it("turn the dialog's choices into absences", () => {
    const choices = new Map([
      [2, "halfPointBye" as const],
      [5, "zeroPointBye" as const],
    ]);
    expect(absencesOf(choices)).toEqual([
      { player: 2, kind: "halfPointBye" },
      { player: 5, kind: "zeroPointBye" },
    ]);
  });
});

describe("Swiss settings form", () => {
  const form = {
    ...defaultSettingsForm(),
    name: "Kauno atviras",
    pairingSystem: "swissDutch" as const,
  };

  it("sends the Swiss settings", () => {
    const values = settingsFormSchema.parse({ ...form, swissRounds: 9, swissFirstColor: "black" });
    expect(toSettingsInput(values).swiss).toEqual({
      rounds: 9,
      firstColor: "black",
      maxHalfByes: 1,
      noHalfByesLast: 2,
    });
  });

  it("needs 1 to 99 rounds, but only for Swiss", () => {
    for (const swissRounds of [0, 100, 2.5, Number.NaN]) {
      const result = settingsFormSchema.safeParse({ ...form, swissRounds });
      expect(result.success).toBe(false);
      expect(result.error?.issues[0]?.message).toBe("errors.invalidRoundCount");
    }
    const roundRobin = { ...form, pairingSystem: "singleRoundRobin" as const, swissRounds: 0 };
    expect(settingsFormSchema.safeParse(roundRobin).success).toBe(true);
  });

  it("needs whole numbers for the ½-point bye limits", () => {
    const result = settingsFormSchema.safeParse({ ...form, swissMaxHalfByes: -1 });
    expect(result.error?.issues[0]?.message).toBe("tournaments.form.wholeNumber");
  });
});

describe("Swiss rounds warning", () => {
  it("warns above half the players, like the domain", () => {
    // Test3: 8 players, 7 rounds got stuck in round 7.
    expect(tooManySwissRounds(7, 8)).toBe(true);
    expect(tooManySwissRounds(5, 8)).toBe(true);
    expect(tooManySwissRounds(4, 8)).toBe(false);
    expect(tooManySwissRounds(7, 14)).toBe(false);
    expect(tooManySwissRounds(7, 13)).toBe(true);
    expect(tooManySwissRounds(7, 0)).toBe(false);
    expect(recommendedMaxRounds(9)).toBe(4);
  });
});
