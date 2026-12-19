import { describe, expect, it } from "vitest";
import type { TournamentSummary_Serialize as TournamentSummary } from "@/lib/bindings";
import { eventStatus, suggestGroups, tournamentRows } from "./groups";

const CUP = "Kalėdinis šaškių turnyras R. Granausko taurei laimėti";

describe("suggested names for joining", () => {
  it("takes the shared name and the text in brackets", () => {
    expect(suggestGroups([`${CUP} (Suaugusių grupė)`, `${CUP} (Vaikų grupė)`])).toEqual({
      event: CUP,
      groups: ["Suaugusių grupė", "Vaikų grupė"],
    });
  });

  it("otherwise takes the shared words at the start", () => {
    expect(suggestGroups(["Kalėdų taurė – A grupė", "Kalėdų taurė – B grupė"])).toEqual({
      event: "Kalėdų taurė",
      groups: ["A grupė", "B grupė"],
    });
    // No name may be left empty: then nothing is shared.
    expect(suggestGroups(["Taurė vaikams", "Taurė"])).toEqual({
      event: "",
      groups: ["Taurė vaikams", "Taurė"],
    });
  });

  it("leaves the shared name empty when the names have nothing in common", () => {
    expect(suggestGroups(["Rudens turnyras", "Pavasario taurė"])).toEqual({
      event: "",
      groups: ["Rudens turnyras", "Pavasario taurė"],
    });
  });
});

const summary = (id: number, over: Partial<TournamentSummary> = {}): TournamentSummary => ({
  id,
  name: `T${id}`,
  place: "Skuodas",
  startDate: "2026-12-19",
  endDate: "2026-12-19",
  status: "finished",
  playerCount: 8,
  ...over,
});

describe("tournament list rows", () => {
  it("folds a tournament with groups into one row where its first group appears", () => {
    const list = [summary(5), summary(3, { endDate: "2026-12-20" }), summary(2), summary(1)];
    const event = {
      id: 7,
      name: CUP,
      groups: [
        { tournament: 1, name: "Suaugusių grupė" },
        { tournament: 3, name: "Vaikų grupė" },
      ],
    };
    const rows = tournamentRows(list, [event]);
    expect(rows.map((r) => (r.kind === "event" ? `E${r.event.id}` : r.tournament.id))).toEqual([
      5,
      "E7",
      2,
    ]);
    const row = rows[1];
    if (row?.kind !== "event") throw new Error("expected the event row");
    expect(row.groups.map((g) => g.id)).toEqual([1, 3]);
    expect(row.playerCount).toBe(16);
    expect([row.startDate, row.endDate]).toEqual(["2026-12-19", "2026-12-20"]);
    expect(row.place).toBe("Skuodas");
    expect(row.status).toBe("finished");
  });

  it("is in progress unless every group is finished, or every group is a draft", () => {
    expect(eventStatus(["finished", "finished"])).toBe("finished");
    expect(eventStatus(["draft", "draft"])).toBe("draft");
    expect(eventStatus(["finished", "draft"])).toBe("started");
    expect(eventStatus(["started", "finished"])).toBe("started");
  });
});
