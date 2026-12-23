import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useNavigate, useSearchParams } from "react-router";
import { BackLink } from "@/components/BackLink";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { RATING_POOLS } from "@/features/local-ratings/lib";
import { useLocalRatings } from "@/features/local-ratings/queries";
import { useLanguage } from "@/features/settings/queries";
import { PlayersList } from "@/features/statistics/components/PlayersList";
import { PlayerView } from "@/features/statistics/components/PlayerView";
import { RatingLine } from "@/features/statistics/components/RatingLine";
import { ResultsBar } from "@/features/statistics/components/ResultsBar";
import { StatisticsFilters } from "@/features/statistics/components/StatisticsFilters";
import { Tile } from "@/features/statistics/components/Tile";
import { TopLists } from "@/features/statistics/components/TopLists";
import {
  parseStatisticsSearch,
  type StatisticsFilter,
  statisticsPath,
} from "@/features/statistics/lib";
import { useClubStatistics, usePlayerStatistics } from "@/features/statistics/queries";
import type { GameKind, PlayerId, RatingPool } from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { formatDay } from "@/lib/formatDay";
import { INTL_LOCALE } from "@/lib/language";
import { displayName } from "@/lib/names";

export function StatisticsPage() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const [search] = useSearchParams();
  const { player, ...filter } = parseStatisticsSearch(search);
  const { data: language = "lt" } = useLanguage();
  const locale = INTL_LOCALE[language];
  const club = useClubStatistics(filter);
  const data = club.data;

  return (
    <section className="grid gap-6">
      {player !== null && <BackLink to={statisticsPath(filter)}>{t("statistics.back")}</BackLink>}
      {player === null && (
        <div className="grid gap-1">
          <h1 className="font-semibold text-2xl">{t("statistics.title")}</h1>
          <p className="max-w-3xl text-muted-foreground text-sm">{t("statistics.intro")}</p>
        </div>
      )}
      <StatisticsFilters
        filter={filter}
        years={data?.years ?? []}
        onChange={(next) => navigate(statisticsPath(next, player), { replace: true })}
      />
      {club.isPending && <p className="text-muted-foreground">{t("app.loading")}</p>}
      {club.isError && (
        <p role="alert" className="text-destructive">
          {errorMessage(t, club.error)}
        </p>
      )}
      {player !== null ? (
        <PlayerSection key={player} player={player} filter={filter} locale={locale} />
      ) : (
        data &&
        (data.games === 0 ? (
          <p className="text-muted-foreground">{t("statistics.empty")}</p>
        ) : (
          <>
            <dl className="flex flex-wrap gap-3">
              <Tile label={t("statistics.columns.tournaments")} value={data.tournaments} />
              <Tile label={t("statistics.players")} value={data.players.length} />
              <Tile label={t("statistics.columns.games")} value={data.games} />
              {data.forfeits > 0 && <Tile label={t("statistics.forfeits")} value={data.forfeits} />}
            </dl>
            <ResultsBar statistics={data} locale={locale} />
            <TopLists statistics={data} filter={filter} locale={locale} />
            <PlayersList players={data.players} filter={filter} locale={locale} />
          </>
        ))
      )}
    </section>
  );
}

type PlayerProps = { player: PlayerId; filter: StatisticsFilter; locale: string };

function PlayerSection({ player, filter, locale }: PlayerProps) {
  const { t } = useTranslation();
  const statistics = usePlayerStatistics(player, filter);
  if (statistics.isPending) return <p className="text-muted-foreground">{t("app.loading")}</p>;
  if (statistics.isError)
    return (
      <p role="alert" className="text-destructive">
        {errorMessage(t, statistics.error)}
      </p>
    );
  if (statistics.data === null)
    return <p className="text-muted-foreground">{t("statistics.playerEmpty")}</p>;
  return (
    <>
      <h1 className="font-semibold text-2xl">{displayName(statistics.data.totals)}</h1>
      <PlayerView statistics={statistics.data} filter={filter} locale={locale}>
        <RatingHistory player={player} game={filter.game} locale={locale} />
      </PlayerView>
    </>
  );
}

/** The player's local rating after each tournament, one time control at a time. */
function RatingHistory({
  player,
  game,
  locale,
}: {
  player: PlayerId;
  game: GameKind | null;
  locale: string;
}) {
  const { t } = useTranslation();
  const ratings = useLocalRatings();
  const [chosen, setChosen] = useState<RatingPool | null>(null);
  const lines = RATING_POOLS.filter(
    (pool) =>
      game === null ||
      (pool === "checkers" || pool === "chess960" ? pool === game : game === "chess"),
  ).flatMap((tc) => ratings.data?.[tc].find((l) => l.player === player) ?? []);
  const line = lines.find((l) => l.timeControl === chosen) ?? lines[0];
  if (ratings.isError)
    return (
      <p role="alert" className="text-destructive">
        {errorMessage(t, ratings.error)}
      </p>
    );
  if (!line) return null;
  return (
    <section className="grid gap-2">
      <h2 className="font-semibold text-lg">{t("statistics.rating")}</h2>
      <p className="text-muted-foreground text-sm">{t("statistics.ratingHint")}</p>
      <ToggleGroup
        type="single"
        variant="outline"
        aria-label={t("localRatings.timeControl")}
        value={line.timeControl}
        onValueChange={(value) => {
          const found = RATING_POOLS.find((tc) => tc === value);
          if (found) setChosen(found);
        }}
      >
        {lines.map((l) => (
          <ToggleGroupItem
            key={l.timeControl}
            value={l.timeControl}
            className="px-4 data-[state=on]:border-success data-[state=on]:bg-success data-[state=on]:font-semibold data-[state=on]:text-success-foreground data-[state=on]:hover:bg-success/90 data-[state=on]:hover:text-success-foreground"
          >
            {t(`tournaments.timeControl.${l.timeControl}`)}
          </ToggleGroupItem>
        ))}
      </ToggleGroup>
      <RatingLine
        label={t("statistics.rating")}
        points={[
          { key: "start", rating: line.start, label: t("statistics.ratingStart") },
          ...line.history.map((e) => ({
            key: String(e.tournament),
            rating: e.report.after,
            label: `${formatDay(e.endDate, locale)} · ${e.name}`,
          })),
        ]}
      />
    </section>
  );
}
