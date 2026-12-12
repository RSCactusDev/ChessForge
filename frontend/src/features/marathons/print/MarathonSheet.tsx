import { num, td, th } from "@/components/print/cells";
import type { PrintT } from "@/components/print/usePrintT";
import type { MarathonSettings, MarathonStandings } from "@/lib/bindings";
import { displayName } from "@/lib/names";
import { formatPlace, formatPoints } from "@/lib/score";
import { stagePlace, stageScore } from "../lib";
import { stageStatus } from "./lib";

type Props = { settings: MarathonSettings; standings: MarathonStandings; p: PrintT };

/** The marathon standings as printed: table, then the stage list and the tiebreak rule. */
export function MarathonSheet({ settings, standings, p }: Props) {
  const { t } = p;
  return (
    <>
      <header className="mb-4 border-black border-b pb-2">
        <p className="font-semibold text-[13pt]">{settings.name}</p>
        <p className="text-[9.5pt]">{t(`marathons.scoring.${settings.scoring}`)}</p>
        <h1 className="mt-2 font-semibold text-[15pt]">{t("marathons.print.title")}</h1>
      </header>
      <table className="w-full">
        <thead>
          <tr>
            <th className={`${th} ${num}`}>{t("print.columns.place")}</th>
            <th className={th}>{t("print.columns.name")}</th>
            {standings.stages.map((stage, i) => (
              <th key={stage.tournament} className={`${th} text-center`} title={stage.name}>
                {t("marathons.standings.stageShort", { number: i + 1 })}
              </th>
            ))}
            <th className={`${th} ${num}`}>{t("marathons.standings.total")}</th>
            <th className={`${th} ${num}`}>{t("marathons.standings.best")}</th>
            <th className={`${th} ${num}`}>{t("marathons.standings.placeSum")}</th>
          </tr>
        </thead>
        <tbody>
          {standings.rows.map((row) => (
            <tr key={row.player} className="break-inside-avoid">
              <td className={`${td} ${num}`}>{formatPlace(row.place, row.placeTo)}</td>
              <td className={td}>{displayName(row)}</td>
              {row.stages.map((result, i) => (
                <td
                  key={standings.stages[i]?.tournament ?? i}
                  className={`${td} text-center tabular-nums`}
                >
                  {result ? (
                    <>
                      {stageScore(result)}
                      <span className="ml-1 text-[8pt]">({stagePlace(result)})</span>
                    </>
                  ) : (
                    "–"
                  )}
                </td>
              ))}
              <td className={`${td} ${num} font-semibold`}>{formatPoints(row.total)}</td>
              <td className={`${td} ${num}`}>{formatPoints(row.best)}</td>
              <td className={`${td} ${num}`}>{row.placeSum}</td>
            </tr>
          ))}
        </tbody>
      </table>
      <section className="mt-4 break-inside-avoid text-[9pt]">
        <p className="font-semibold">{t("marathons.print.stages")}</p>
        <ul>
          {standings.stages.map((stage, i) => (
            <li key={stage.tournament}>
              {t("marathons.standings.stageShort", { number: i + 1 })} – {stage.name} (
              {stageStatus(stage, p)})
            </li>
          ))}
        </ul>
        <p className="mt-2">{t("marathons.print.legend")}</p>
        <p>{t("marathons.page.tiebreakNote")}</p>
      </section>
    </>
  );
}
