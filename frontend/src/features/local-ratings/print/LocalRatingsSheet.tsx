import { Fragment } from "react";
import { num, td, th } from "@/components/print/cells";
import type { PrintT } from "@/components/print/usePrintT";
import type { LocalRating_Serialize as LocalRating, TimeControl } from "@/lib/bindings";
import { formatDay } from "@/lib/formatDay";
import { displayName } from "@/lib/names";
import { formatChange } from "@/lib/ratingFormat";
import { formatPoints } from "@/lib/score";
import { lastChange } from "../lib";

type Props = {
  lines: LocalRating[];
  timeControl: TimeControl;
  history: boolean;
  /** When printed (the frontend's date). */
  date: string;
  clubStart: number;
  p: PrintT;
};

export function LocalRatingsSheet({ lines, timeControl, history, date, clubStart, p }: Props) {
  const { t, locale } = p;
  return (
    <>
      <header className="mb-4 border-black border-b pb-2">
        <p className="text-[9.5pt]">
          {t("localRatings.print.asOf", { date: formatDay(date, locale) })}
        </p>
        <h1 className="mt-1 font-semibold text-[15pt]">
          {t("localRatings.print.title", {
            timeControl: t(`tournaments.timeControl.${timeControl}`),
          })}
        </h1>
      </header>
      <table className="w-full">
        <thead>
          <tr>
            <th className={`${th} ${num}`}>{t("localRatings.columns.rank")}</th>
            <th className={th}>{t("localRatings.columns.name")}</th>
            <th className={`${th} ${num}`}>{t("localRatings.columns.rating")}</th>
            <th className={`${th} ${num}`}>{t("localRatings.columns.games")}</th>
            <th className={`${th} ${num}`}>{t("localRatings.columns.start")}</th>
            <th className={`${th} ${num}`}>{t("localRatings.columns.lastChange")}</th>
          </tr>
        </thead>
        <tbody>
          {lines.map((line, i) => {
            const change = lastChange(line);
            return (
              <Fragment key={line.player}>
                <tr className="break-inside-avoid">
                  <td className={`${td} ${num}`}>{i + 1}</td>
                  <td className={`${td} font-semibold`}>{displayName(line)}</td>
                  <td className={`${td} ${num} font-semibold`}>{line.rating}</td>
                  <td className={`${td} ${num}`}>{line.games}</td>
                  <td className={`${td} ${num}`}>
                    {line.start}
                    {!line.startFromFide && "*"}
                  </td>
                  <td className={`${td} ${num}`}>
                    {change === null ? "—" : formatChange(change, locale)}
                  </td>
                </tr>
                {history &&
                  line.history.map((e) => (
                    <tr key={e.tournament} className="break-inside-avoid text-[8.5pt]">
                      <td />
                      <td className="py-0.5 pl-4" colSpan={2}>
                        {formatDay(e.endDate, locale)} · {e.name}
                      </td>
                      <td className={`${num} py-0.5`}>{e.report.games.length}</td>
                      <td className={`${num} py-0.5`}>
                        {formatPoints(e.report.score)} · {e.report.before} → {e.report.after}
                      </td>
                      <td className={`${num} py-0.5`}>{formatChange(e.report.change, locale)}</td>
                    </tr>
                  ))}
              </Fragment>
            );
          })}
        </tbody>
      </table>
      <p className="mt-4 text-[9pt]">
        {t("localRatings.print.clubStartNote", { rating: clubStart })}
      </p>
    </>
  );
}
