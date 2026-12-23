import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import type {
  PlayerCount_Serialize as PlayerCount,
  RoundTotals,
  TournamentPlayer_Serialize as TournamentPlayer,
  TournamentPlayerId,
  TournamentStatistics_Serialize as TournamentStatistics,
} from "@/lib/bindings";
import { displayName } from "@/lib/names";
import { ResultsBar } from "./ResultsBar";
import { Tile } from "./Tile";

type Props = {
  statistics: TournamentStatistics;
  players: ReadonlyMap<TournamentPlayerId, TournamentPlayer>;
  /** A chess tournament: it has performance ratings. */
  performance: boolean;
  /** Chess + checkers: an upset says which game it was. */
  mixedGames: boolean;
  locale: string;
};

/** One tournament: how games ended, highlights, and who took part. */
export function TournamentStatisticsView({
  statistics,
  players,
  performance,
  mixedGames,
  locale,
}: Props) {
  const { t } = useTranslation();
  const { totals, rounds, upsets, streaks, performances } = statistics;
  const name = (id: TournamentPlayerId) => {
    const p = players.get(id);
    return p ? displayName(p) : "";
  };
  return (
    <div className="grid gap-6">
      <p className="max-w-3xl text-muted-foreground text-sm">{t("statistics.tournamentIntro")}</p>
      <dl className="flex flex-wrap gap-3">
        <Tile label={t("statistics.players")} value={players.size} />
        <Tile label={t("statistics.closedRounds")} value={rounds.length} />
        <Tile label={t("statistics.columns.games")} value={totals.games} />
        {totals.forfeits > 0 && <Tile label={t("statistics.forfeits")} value={totals.forfeits} />}
      </dl>

      {totals.games > 0 && <ResultsBar statistics={totals} locale={locale} />}
      {rounds.length > 0 && <Rounds rounds={rounds} />}

      <section className="grid gap-3" aria-labelledby="highlights-title">
        <h2 id="highlights-title" className="font-semibold text-lg">
          {t("statistics.highlights")}
        </h2>
        <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
          <Highlight title={t("statistics.upset")} none={t("statistics.upsetNone")}>
            {upsets.map((u) => (
              <Holder
                key={`${u.round}-${u.winner}`}
                value={`+${u.loserRating - u.winnerRating}`}
                name={`${name(u.winner)} (${u.winnerRating})`}
                detail={`${t("statistics.upsetOver", {
                  player: name(u.loser),
                  rating: u.loserRating,
                  round: u.round,
                })}${mixedGames ? ` · ${t(`tournaments.game.${u.game}`)}` : ""}`}
              />
            ))}
          </Highlight>
          <Highlight title={t("statistics.streak")} none={t("statistics.streakNone")}>
            {streaks.map((s) => (
              <Holder
                key={`${s.player}-${s.fromRound}`}
                value={String(s.wins)}
                name={name(s.player)}
                detail={t("statistics.streakRounds", { from: s.fromRound, to: s.toRound })}
              />
            ))}
          </Highlight>
          {performance && (
            <Highlight
              title={t("statistics.performance")}
              none={t("statistics.performanceNone", { min: statistics.minGamesForPerformance })}
            >
              {performances.map((p) => (
                <Holder key={p.player} value={String(p.performance)} name={name(p.player)} />
              ))}
            </Highlight>
          )}
        </div>
      </section>

      <section className="grid gap-3" aria-labelledby="who-title">
        <h2 id="who-title" className="font-semibold text-lg">
          {t("statistics.whoPlayed")}
        </h2>
        <div className="grid items-start gap-4 md:grid-cols-2 2xl:grid-cols-4">
          <Counts title={t("statistics.cities")} counts={statistics.cities} label={(c) => c} />
          <Counts title={t("statistics.clubs")} counts={statistics.clubs} label={(c) => c} />
          <Counts
            title={t("statistics.ages")}
            hint={t("statistics.agesHint")}
            counts={statistics.ages}
            label={(a) => t(`statistics.age.${a}`)}
          />
          <Counts
            title={t("statistics.sexes")}
            counts={statistics.sexes}
            label={(s) => t(`statistics.sex.${s}`)}
          />
        </div>
      </section>
    </div>
  );
}

function Rounds({ rounds }: { rounds: readonly RoundTotals[] }) {
  const { t } = useTranslation();
  const columns = ["games", "whiteWins", "draws", "blackWins", "forfeits"] as const;
  return (
    <section className="grid gap-2" aria-labelledby="rounds-title">
      <h2 id="rounds-title" className="font-semibold text-lg">
        {t("statistics.byRound")}
      </h2>
      <Table className="max-w-3xl">
        <TableHeader>
          <TableRow>
            <TableHead>{t("statistics.round")}</TableHead>
            {columns.map((c) => (
              <TableHead key={c} className="text-right">
                {t(c === "games" ? "statistics.columns.games" : `statistics.${c}`)}
              </TableHead>
            ))}
          </TableRow>
        </TableHeader>
        <TableBody>
          {rounds.map(({ round, totals }) => (
            <TableRow key={round}>
              <TableCell className="tabular-nums">{round}</TableCell>
              {columns.map((c) => (
                <TableCell key={c} className="text-right tabular-nums">
                  {totals[c]}
                </TableCell>
              ))}
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </section>
  );
}

function Highlight({
  title,
  none,
  children,
}: {
  title: string;
  /** Shown when nobody has it. */
  none: string;
  children: ReactNode[];
}) {
  return (
    <section className="rounded-md border p-4">
      <h3 className="font-semibold">{title}</h3>
      {children.length === 0 ? (
        <p className="pt-2 text-muted-foreground text-sm">{none}</p>
      ) : (
        <ul className="grid gap-3 pt-2 text-sm">{children}</ul>
      )}
    </section>
  );
}

function Holder({ value, name, detail }: { value: string; name: string; detail?: string }) {
  return (
    <li className="flex items-baseline gap-3">
      <span className="font-semibold text-xl tabular-nums">{value}</span>
      <span className="grid">
        <span className="font-medium">{name}</span>
        {detail && <span className="text-muted-foreground">{detail}</span>}
      </span>
    </li>
  );
}

/** How many players share each value, with bars to compare them. */
function Counts<T extends string>({
  title,
  hint,
  counts,
  label,
}: {
  title: string;
  hint?: string;
  counts: readonly PlayerCount<T>[];
  label: (value: T) => string;
}) {
  const { t } = useTranslation();
  const most = Math.max(1, ...counts.map((c) => c.players));
  const filled = counts.some((c) => c.value !== null);
  return (
    <section className="rounded-md border p-4">
      <h3 className="font-semibold">{title}</h3>
      {hint && <p className="text-muted-foreground text-xs">{hint}</p>}
      {!filled ? (
        <p className="pt-2 text-muted-foreground text-sm">{t("statistics.noneFilled")}</p>
      ) : (
        <ul className="grid gap-2 pt-2 text-sm">
          {counts.map(({ value, players }) => (
            <li key={value ?? ""} className="grid gap-1">
              <span className="flex justify-between gap-3">
                <span className={value === null ? "text-muted-foreground" : "break-words"}>
                  {value === null ? t("statistics.notFilled") : label(value)}
                </span>
                <span className="font-medium tabular-nums">{players}</span>
              </span>
              <span
                aria-hidden
                className={`h-1.5 rounded-r-sm ${value === null ? "bg-muted-foreground/40" : "bg-foreground"}`}
                style={{ width: `${(100 * players) / most}%` }}
              />
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
