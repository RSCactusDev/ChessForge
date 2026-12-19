import { cn } from "cn";
import { TrendingUp, Trophy } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Link } from "react-router";
import { Button } from "@/components/ui/button";
import type { TournamentDetails_Serialize as Tournament } from "@/lib/bindings";
import { PairRoundButton } from "./PairRoundButton";

const STATUS_STYLE = {
  pending: "border-dashed",
  published: "border-primary",
  closed: "border-success bg-success text-success-foreground hover:bg-success/90",
} as const;

/** Rounds 1…n with their status, and the button that pairs the next one. */
export function RoundsStrip({ tournament }: { tournament: Tournament }) {
  const { t } = useTranslation();
  const numbers = Array.from({ length: tournament.roundCount }, (_, i) => i + 1);
  const next = tournament.nextRound;

  return (
    <section className="grid gap-3" aria-labelledby="rounds-title">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h2 id="rounds-title" className="font-semibold text-lg">
          {t("rounds.title")}
        </h2>
        <div className="flex flex-wrap gap-2">
          <Button variant="outline" asChild>
            <Link to={`/tournaments/${tournament.id}/standings`}>
              <Trophy />
              {t("standings.open")}
            </Link>
          </Button>
          <Button variant="outline" asChild>
            <Link to={`/tournaments/${tournament.id}/ratings`}>
              <TrendingUp />
              {t("ratings.open")}
            </Link>
          </Button>
        </div>
      </div>
      <ol className="flex flex-wrap gap-2">
        {numbers.map((number) => {
          const round = tournament.rounds[number - 1];
          const label = t("rounds.round", { number });
          return (
            <li key={number}>
              {round ? (
                <Link
                  to={`/tournaments/${tournament.id}/rounds/${number}`}
                  className={cn(
                    "grid min-w-28 gap-0.5 rounded-md border px-3 py-2 text-sm",
                    round.status !== "closed" && "hover:bg-accent",
                    STATUS_STYLE[round.status],
                  )}
                >
                  <span className="font-medium">{label}</span>
                  <span
                    className={cn(
                      "text-xs",
                      round.status === "closed" ? "opacity-90" : "text-muted-foreground",
                    )}
                  >
                    {t(`rounds.status.${round.status}`)}
                  </span>
                </Link>
              ) : (
                <span className="grid min-w-28 rounded-md border border-dashed px-3 py-2 text-muted-foreground text-sm opacity-60">
                  {label}
                </span>
              )}
            </li>
          );
        })}
      </ol>
      {tournament.rounds.length === 0 && (
        <p className="text-muted-foreground text-sm">{t("rounds.none")}</p>
      )}
      {tournament.firstColor && (
        // Swiss: the round 1 color (drawn by lot or set), for the record.
        <p className="text-muted-foreground text-sm">
          {t(`rounds.firstColorDecided.${tournament.firstColor}`)}
        </p>
      )}
      {next !== null ? (
        <PairRoundButton tournament={tournament} round={next} />
      ) : tournament.status === "finished" ? (
        <p className="text-muted-foreground text-sm">{t("rounds.finished")}</p>
      ) : (
        <p className="text-muted-foreground text-sm">{t("rounds.waitForClose")}</p>
      )}
    </section>
  );
}
