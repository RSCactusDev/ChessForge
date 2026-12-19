import { cn } from "cn";
import { useTranslation } from "react-i18next";
import { PlayerName } from "@/components/PlayerName";
import type {
  ColorCell,
  TournamentDetails_Serialize as Tournament,
  TournamentPlayer_Serialize as TournamentPlayer,
  TournamentPlayerId,
} from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { useColorHistory } from "../queries";
import { hasCheckersGames } from "../standings";
import { ColorMark } from "./ColorMark";

type Props = {
  tournament: Tournament;
  players: ReadonlyMap<TournamentPlayerId, TournamentPlayer>;
};

/** Each player's colors round by round, runs of three or more highlighted. */
export function ColorsTable({ tournament, players }: Props) {
  const { t } = useTranslation();
  const history = useColorHistory(tournament.id);

  if (history.isPending) return <p className="text-muted-foreground">{t("app.loading")}</p>;
  if (history.isError) {
    return (
      <p role="alert" className="text-destructive">
        {errorMessage(t, history.error)}
      </p>
    );
  }
  const { rounds, rows } = history.data;
  if (rounds === 0) return <p className="text-muted-foreground">{t("standings.colors.none")}</p>;
  // Flagged by the domain (runs of three or more over the board).
  const hasLongRun = (r: (typeof rows)[number]) => r.cells.some((c) => c.inLongRun);
  const withLongRun = rows.filter(hasLongRun).length;
  const cycle =
    tournament.settings.pairingSystem === "doubleRoundRobin" ? tournament.roundCount / 2 : 0;
  const cellBase = "border px-1.5 py-1 text-center tabular-nums";

  const title = (c: ColorCell) => {
    const base = t(`standings.colors.${c.color === "none" ? "notPlayed" : c.color}`, {
      round: c.round,
    });
    const withForfeit = c.forfeit ? t("standings.colors.forfeit", { color: base }) : base;
    return c.inLongRun ? `${withForfeit}. ${t("standings.colors.longRun")}` : withForfeit;
  };

  return (
    <section className="grid gap-3">
      <p className="text-muted-foreground text-sm">{t("standings.colors.hint")}</p>
      <p className={cn("text-sm", withLongRun > 0 ? "text-warning" : "text-muted-foreground")}>
        {withLongRun > 0
          ? t("standings.colors.longRunCount", { count: withLongRun })
          : t("standings.colors.noLongRun")}
      </p>
      <div className="overflow-x-auto">
        <table className="border-collapse text-sm">
          <thead>
            <tr className="text-muted-foreground">
              <th className={cn(cellBase, "font-medium")}>{t("standings.columns.startNumber")}</th>
              <th className={cn(cellBase, "text-left font-medium")}>
                {t("standings.columns.name")}
              </th>
              {Array.from({ length: rounds }, (_, i) => i + 1).map((n) => (
                <th
                  key={n}
                  className={cn(
                    cellBase,
                    "min-w-8 font-medium",
                    // A thicker line where the second cycle starts.
                    cycle > 0 && n === cycle + 1 && "border-l-2 border-l-foreground/40",
                  )}
                >
                  {n}
                </th>
              ))}
              <th className={cn(cellBase, "font-medium")}>
                <abbr title={t("standings.colors.whitesTitle")} className="no-underline">
                  {t("standings.colors.whites")}
                </abbr>
              </th>
              <th className={cn(cellBase, "font-medium")}>
                <abbr title={t("standings.colors.blacksTitle")} className="no-underline">
                  {t("standings.colors.blacks")}
                </abbr>
              </th>
              <th className={cn(cellBase, "font-medium")}>{t("standings.colors.longest")}</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((row) => {
              const p = players.get(row.player);
              return (
                <tr key={row.player}>
                  <td className={cellBase}>{p?.startNumber ?? ""}</td>
                  <td className={cn(cellBase, "whitespace-nowrap text-left")}>
                    {p && <PlayerName player={p} />}
                  </td>
                  {row.cells.map((c) => (
                    <td
                      key={c.round}
                      title={title(c)}
                      className={cn(
                        cellBase,
                        "text-base leading-none",
                        c.forfeit && "opacity-40",
                        c.inLongRun && "bg-warning/25 font-semibold text-warning",
                        cycle > 0 && c.round === cycle + 1 && "border-l-2 border-l-foreground/40",
                      )}
                    >
                      <ColorMark color={c.color} />
                      {c.checkers && (
                        <sup className="ml-px text-[0.6rem]">{t("standings.checkersMark")}</sup>
                      )}
                    </td>
                  ))}
                  <td className={cellBase}>{row.whites}</td>
                  <td className={cellBase}>{row.blacks}</td>
                  <td className={cn(cellBase, hasLongRun(row) && "font-semibold text-warning")}>
                    {row.longestRun}
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
      <p className="text-muted-foreground text-xs">
        <ColorMark color="white" /> {t("print.colorsKey.white")}, <ColorMark color="black" />{" "}
        {t("print.colorsKey.black")}, {t("standings.colors.legend")}
      </p>
      {hasCheckersGames(rows.flatMap((r) => r.cells)) && (
        <p className="text-muted-foreground text-xs">{t("standings.checkersLegend")}</p>
      )}
    </section>
  );
}
