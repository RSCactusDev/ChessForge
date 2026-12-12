import { useTranslation } from "react-i18next";
import type { RatedGame_Serialize as RatedGame, TournamentPlayerId } from "@/lib/bindings";
import { formatHundredths } from "@/lib/ratingFormat";
import { formatPoints } from "@/lib/score";

type Props = {
  games: RatedGame[];
  /** Opponent names, by tournament entry. */
  names: Map<TournamentPlayerId, string>;
  locale: string;
};

/** The games behind one local rating change, against the opponents' local ratings. */
export function GamesTable({ games, names, locale }: Props) {
  const { t } = useTranslation();
  const columns = ["round", "opponent", "opponentRating", "score", "expected", "change"] as const;
  return (
    <table className="text-sm">
      <thead className="text-muted-foreground">
        <tr>
          {columns.map((c) => (
            <th
              key={c}
              className={
                c === "opponent"
                  ? "px-2 py-1 text-left font-medium"
                  : "px-2 py-1 text-right font-medium"
              }
            >
              {t(`localRatings.gameColumns.${c}`)}
            </th>
          ))}
        </tr>
      </thead>
      <tbody className="tabular-nums">
        {games.map((g) => (
          <tr key={g.round}>
            <td className="px-2 py-1 text-right">{g.round}</td>
            <td className="px-2 py-1">{names.get(g.opponent) ?? ""}</td>
            <td className="px-2 py-1 text-right">{g.opponentRating}</td>
            <td className="px-2 py-1 text-right">{formatPoints(g.score)}</td>
            <td className="px-2 py-1 text-right">{formatHundredths(g.expected, locale)}</td>
            <td className="px-2 py-1 text-right">
              {g.change === null ? "—" : formatHundredths(g.change, locale, true)}
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
