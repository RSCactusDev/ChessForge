import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import type {
  FideListPlayer_Serialize as FideListPlayer,
  NameMatch_Serialize as NameMatch,
  PlayerDetails_Serialize as PlayerDetails,
  PlayerId,
} from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { compareNames, displayName } from "@/lib/names";
import { useLinkFidePlayers } from "../queries";

type Props = {
  matches: readonly NameMatch[];
  players: ReadonlyMap<PlayerId, PlayerDetails>;
};

/**
 * Players without a FIDE ID whose name is in the FIDE list. Nothing is ticked:
 * a name alone can match the wrong person, so the arbiter picks the entry.
 * Keyed by the comparison, so a fresh one starts with nothing picked.
 */
export function NameMatches({ matches, players }: Props) {
  const { t } = useTranslation();
  const link = useLinkFidePlayers();
  const [picked, setPicked] = useState<Map<PlayerId, number>>(new Map());

  const sorted = [...matches].sort((a, b) => {
    const pa = players.get(a.player);
    const pb = players.get(b.player);
    return pa && pb ? compareNames(pa, pb) : 0;
  });
  const toggle = (player: PlayerId, fideId: number) =>
    setPicked((map) => {
      const next = new Map(map);
      if (next.get(player) === fideId) next.delete(player);
      else next.set(player, fideId);
      return next;
    });
  const details = (c: FideListPlayer) =>
    [
      c.title,
      c.federation,
      c.birthYear === null ? null : t("players.ratingUpdates.byName.born", { year: c.birthYear }),
      c.inactive ? t("players.ratingUpdates.byName.inactive") : null,
    ]
      .filter((part) => part !== null && part !== "")
      .join(" · ");
  const ratings = (c: FideListPlayer) =>
    [c.standardRating, c.rapidRating, c.blitzRating].map((r) => r ?? "–").join(" / ");

  return (
    <div className="grid gap-2 border-t pt-3">
      <div>
        <p className="font-medium">{t("players.ratingUpdates.byName.title")}</p>
        <p className="text-muted-foreground">{t("players.ratingUpdates.byName.description")}</p>
      </div>
      {link.isSuccess && (
        <p role="status" className="text-success">
          {t("players.ratingUpdates.byName.done", { count: link.data })}
        </p>
      )}
      <div className="max-h-64 overflow-y-auto rounded-md border">
        <table className="w-full">
          <thead className="sticky top-0 bg-background text-muted-foreground">
            <tr>
              <th className="w-8 px-2 py-1.5">
                <span className="sr-only">{t("players.ratingUpdates.byName.pick")}</span>
              </th>
              <th className="px-2 py-1.5 text-left font-medium">{t("players.columns.name")}</th>
              <th className="px-2 py-1.5 text-left font-medium">{t("players.columns.fideId")}</th>
              <th className="px-2 py-1.5 text-left font-medium">
                {t("players.ratingUpdates.byName.details")}
              </th>
              <th className="px-2 py-1.5 text-right font-medium">
                {t("players.ratingUpdates.byName.ratings")}
              </th>
            </tr>
          </thead>
          <tbody>
            {sorted.flatMap((m) => {
              const p = players.get(m.player);
              const name = p ? displayName(p) : "";
              return m.candidates.map((c, i) => (
                <tr key={`${m.player}-${c.fideId}`} className={i === 0 ? "border-t" : ""}>
                  <td className="px-2 py-1.5">
                    <input
                      type="checkbox"
                      className="size-4 accent-primary"
                      checked={picked.get(m.player) === c.fideId}
                      onChange={() => toggle(m.player, c.fideId)}
                      aria-label={t("players.ratingUpdates.byName.select", {
                        name,
                        fideId: c.fideId,
                      })}
                    />
                  </td>
                  <td className="px-2 py-1.5">{i === 0 ? name : ""}</td>
                  <td className="px-2 py-1.5 tabular-nums">{c.fideId}</td>
                  <td className="px-2 py-1.5 text-muted-foreground">{details(c)}</td>
                  <td className="whitespace-nowrap px-2 py-1.5 text-right tabular-nums">
                    {ratings(c)}
                  </td>
                </tr>
              ));
            })}
          </tbody>
        </table>
      </div>
      {link.isError && (
        <p role="alert" className="text-destructive">
          {errorMessage(t, link.error)}
        </p>
      )}
      <Button
        type="button"
        variant="outline"
        className="w-fit"
        disabled={picked.size === 0 || link.isPending}
        onClick={() => link.mutate([...picked].map(([player, fideId]) => ({ player, fideId })))}
      >
        {t("players.ratingUpdates.byName.apply", { count: picked.size })}
      </Button>
    </div>
  );
}
