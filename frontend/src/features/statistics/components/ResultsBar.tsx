import { useTranslation } from "react-i18next";
import type { ResultTotals } from "@/lib/bindings";
import { formatShare } from "../lib";

/** White is white and Black is black, so both need an edge to show on any theme. */
const PARTS = [
  ["whiteWins", "bg-white"],
  ["draws", "bg-neutral-400"],
  ["blackWins", "bg-black"],
] as const;

/** How the games ended: White wins, draws and Black wins as parts of one bar. */
export function ResultsBar({
  statistics,
  locale,
}: {
  statistics: Omit<ResultTotals, "forfeits">;
  locale: string;
}) {
  const { t } = useTranslation();
  const { games } = statistics;
  return (
    <section className="grid max-w-3xl gap-2" aria-labelledby="results-title">
      <h2 id="results-title" className="font-semibold text-lg">
        {t("statistics.results")}
      </h2>
      <div aria-hidden className="flex h-5 gap-0.5">
        {PARTS.map(
          ([part, color]) =>
            statistics[part] > 0 && (
              <div
                key={part}
                className={`rounded-sm border border-neutral-500 ${color}`}
                style={{ flexGrow: statistics[part], flexBasis: 0 }}
                title={`${t(`statistics.${part}`)}: ${statistics[part]}`}
              />
            ),
        )}
      </div>
      <ul className="flex flex-wrap gap-x-6 gap-y-1 text-sm">
        {PARTS.map(([part, color]) => (
          <li key={part} className="flex items-center gap-2">
            <span aria-hidden className={`size-3 rounded-sm border border-neutral-500 ${color}`} />
            <span className="text-muted-foreground">{t(`statistics.${part}`)}</span>
            <span className="font-medium tabular-nums">
              {statistics[part]} ({formatShare(statistics[part], games, locale)})
            </span>
          </li>
        ))}
      </ul>
    </section>
  );
}
