import { describe, expect, it } from "vitest";
import type { TournamentSummary_Serialize as TournamentSummary } from "@/lib/bindings";
import {
  eventStatus,
  filterRows,
  groupRoundPath,
  NO_FILTER,
  suggestGroups,
  tournamentRows,
} from "./groups";

const CUP = "Kalėdinis šaškių turnyras R. Granausko taurei laimėti";

describe("switching groups on a round page", () => {
  it("opens the same round of the other group", () => {
    expect(groupRoundPath(7, 2, 2)).toBe("/tournaments/7/rounds/2");
    expect(groupRoundPath(7, 2, 5)).toBe("/tournaments/7/rounds/2");
  });

  it("opens the latest round when the other group isn't that far", () => {
    expect(groupRoundPath(7, 4, 2)).toBe("/tournaments/7/rounds/2");
  });

  it("opens the tournament page when the other group has no rounds", () => {
    expect(groupRoundPath(7, 1, 0)).toBe("/tournaments/7");
  });
});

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

describe("tournament list filters", () => {
  const rows = tournamentRows(
    [
      summary(1, { startDate: "2026-12-19", endDate: "2026-12-20", status: "started" }),
      summary(2, { startDate: "2026-11-01", endDate: "2026-11-01" }),
      summary(3, { startDate: "2025-12-24", endDate: "2025-12-26", status: "draft" }),
    ],
    [],
  );
  const ids = (filter: Partial<typeof NO_FILTER>) =>
    filterRows(rows, { ...NO_FILTER, ...filter }).map((r) =>
      r.kind === "tournament" ? r.tournament.id : r.event.id,
    );

  it("filters by status", () => {
    expect(ids({})).toEqual([1, 2, 3]);
    expect(ids({ status: "finished" })).toEqual([2]);
    expect(ids({ status: "draft" })).toEqual([3]);
  });

  it("keeps tournaments held at least partly in the date range", () => {
    expect(ids({ from: "2026-01-01" })).toEqual([1, 2]);
    expect(ids({ to: "2025-12-31" })).toEqual([3]);
    // Ends on the 20th: inside a range starting that day.
    expect(ids({ from: "2026-12-20", to: "2026-12-31" })).toEqual([1]);
    expect(ids({ from: "2026-11-02", to: "2026-12-18" })).toEqual([]);
    expect(ids({ from: "2026-01-01", status: "started" })).toEqual([1]);
  });
});
