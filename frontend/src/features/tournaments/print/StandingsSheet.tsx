import type { PrintT } from "@/components/print/usePrintT";
import type { StandingsSheet_Serialize as Sheet } from "@/lib/bindings";
import type { LocalStanding, LocalStandings } from "@/lib/localStanding";
import { formatPlace, formatPoints } from "@/lib/score";
import { categoryLabel } from "../category";
import { formatChange } from "../ratings";
import { formatTiebreak, tiebreakKey } from "../standings";
import { isFinalSheet, num, Place, PlayerName, td, th } from "./cells";
import { PrintHeader } from "./PrintHeader";

type Props = {
  sheet: Sheet;
  withRatingChange: boolean;
  /** Local rating after the tournament and its change, when printed. */
  localRatings?: LocalStandings;
  p: PrintT;
};

/** Title for standings and crosstable printouts. */
export function afterRoundTitle(
  kind: "standings" | "crosstable",
  afterRound: number,
  roundCount: number,
  { t }: PrintT,
): string {
  if (afterRound === 0) return t("print.standingsBefore");
  if (afterRound === roundCount) {
    return t(kind === "standings" ? "print.standingsFinal" : "print.crosstableFinal");
  }
  return t(kind === "standings" ? "print.standingsAfter" : "print.crosstableAfter", {
    number: afterRound,
  });
}

/** "Final standings: Šiauliai, under 16" when only a category is listed. */
export function standingsTitle(
  sheet: Pick<Sheet, "afterRound" | "roundCount" | "category">,
  p: PrintT,
): string {
  const title = afterRoundTitle("standings", sheet.afterRound, sheet.roundCount, p);
  return sheet.category ? `${title}: ${categoryLabel(p.t, sheet.category)}` : title;
}

export function StandingsSheet({ sheet, withRatingChange, localRatings, p }: Props) {
  const { t, locale } = p;
  const final = isFinalSheet(sheet);
  return (
    <>
      <PrintHeader header={sheet.header} title={standingsTitle(sheet, p)} p={p} />
      <table className="w-full">
        <thead>
          <tr>
            <th className={`${th} ${num}`}>{t("print.columns.place")}</th>
            {sheet.category && (
              <th className={`${th} ${num}`}>{t("standings.category.overall")}</th>
            )}
            <th className={`${th} ${num}`}>{t("print.columns.startNumber")}</th>
            <th className={th}>{t("print.columns.name")}</th>
            <th className={`${th} ${num}`}>
              {sheet.header.mixedGames ? t("tournaments.ratingChess") : t("print.columns.rating")}
            </th>
            {sheet.header.mixedGames && (
              <th className={`${th} ${num}`}>{t("tournaments.ratingCheckers")}</th>
            )}
            <th className={`${th} ${num}`}>{t("print.columns.points")}</th>
            {sheet.tiebreaks.map((tb) => (
              <th key={tb} className={`${th} ${num}`} title={t(`tournaments.tiebreak.${tb}`)}>
                {t(`standings.tiebreakShort.${tb}`)}
              </th>
            ))}
            {withRatingChange && (
              <th className={`${th} ${num}`}>{t("print.columns.ratingChange")}</th>
            )}
            {localRatings && (
              <>
                <th className={`${th} ${num}`}>{t("localRatings.ratingColumn")}</th>
                <th className={`${th} ${num}`}>{t("localRatings.changeColumn")}</th>
              </>
            )}
          </tr>
        </thead>
        <tbody>
          {sheet.lines.map((l) => (
            <tr key={l.player.id}>
              <td className={`${td} ${num}`}>
                <Place place={l.place} placeTo={l.placeTo} final={final} p={p} />
              </td>
              {sheet.category && (
                <td className={`${td} ${num} whitespace-nowrap`}>
                  {l.overall && formatPlace(l.overall.place, l.overall.placeTo)}
                </td>
              )}
              <td className={`${td} ${num}`}>{l.player.startNumber}</td>
              <td className={td}>
                <PlayerName player={l.player} />
                {l.withdrawn && <span className="ml-2 text-[9pt]">({t("print.withdrawn")})</span>}
              </td>
              <td className={`${td} ${num}`}>{l.player.rating ?? ""}</td>
              {sheet.header.mixedGames && (
                <td className={`${td} ${num}`}>{l.player.checkersRating ?? ""}</td>
              )}
              <td className={`${td} ${num} font-semibold`}>{formatPoints(l.points)}</td>
              {l.tiebreaks.map((v, i) => (
                <td key={sheet.tiebreaks[i]} className={`${td} ${num}`}>
                  {formatTiebreak(v)}
                </td>
              ))}
              {withRatingChange && (
                <td className={`${td} ${num}`}>
                  {l.ratingChange === null ? "—" : formatChange(l.ratingChange, locale)}
                </td>
              )}
              {localRatings && <LocalCells local={localRatings.get(l.player.id)} locale={locale} />}
            </tr>
          ))}
        </tbody>
      </table>
      {sheet.category && sheet.lines.length === 0 && (
        <p className="mt-3">{t("standings.category.none")}</p>
      )}
      {sheet.category && <p className="mt-3 text-[8.5pt]">{t("standings.category.note")}</p>}
      {sheet.tiebreaks.length > 0 && (
        <p className="mt-3 text-[8.5pt]">{tiebreakKey(t, sheet.tiebreaks)}</p>
      )}
      <AnnulledList players={sheet.annulled} p={p} />
      {localRatings && <p className="mt-4 text-[9pt]">{t("localRatings.standingsHint")}</p>}
    </>
  );
}

function LocalCells({ local, locale }: { local: LocalStanding | undefined; locale: string }) {
  return (
    <>
      <td className={`${td} ${num}`}>{local?.after ?? "—"}</td>
      <td className={`${td} ${num}`}>{local ? formatChange(local.change, locale) : "—"}</td>
    </>
  );
}

export function AnnulledList({ players, p: { t } }: { players: Sheet["annulled"]; p: PrintT }) {
  if (players.length === 0) return null;
  return (
    <section className="mt-4">
      <p className="font-semibold">{t("print.annulled")}</p>
      <ul>
        {players.map((player) => (
          <li key={player.id}>
            {player.startNumber}. <PlayerName player={player} />
          </li>
        ))}
      </ul>
    </section>
  );
}
