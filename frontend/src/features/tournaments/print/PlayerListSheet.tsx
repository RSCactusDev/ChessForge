import type { PrintT } from "@/components/print/usePrintT";
import type {
  PlayerListLine_Serialize as PlayerListLine,
  PlayerListSheet_Serialize as Sheet,
} from "@/lib/bindings";
import { num, PlayerName, td, th } from "./cells";
import { PrintHeader } from "./PrintHeader";

/** "withdrawn from round 4" (with "games annulled" when they are), or "". */
export function withdrawalNote(line: PlayerListLine, { t }: PrintT): string {
  const w = line.withdrawn;
  if (!w) return "";
  return t(w.annulled ? "print.withdrawnAnnulled" : "print.withdrawnFrom", {
    number: w.fromRound,
  });
}

/** The tournament's players: start number, name, FIDE ID, rating, city, club and birth year. */
export function PlayerListSheet({ sheet, p }: { sheet: Sheet; p: PrintT }) {
  const { t } = p;
  // FIDE doesn't rate checkers: no FIDE ID column.
  const fide = sheet.header.timeControl !== "checkers";
  return (
    <>
      <PrintHeader header={sheet.header} title={t("print.kinds.playerList")} p={p} />
      <table className="w-full">
        <thead>
          <tr>
            <th className={`${th} ${num}`}>{t("print.columns.startNumber")}</th>
            <th className={th}>{t("print.columns.name")}</th>
            {fide && <th className={`${th} ${num}`}>{t("print.columns.fideId")}</th>}
            <th className={`${th} ${num}`}>
              {sheet.header.mixedGames ? t("tournaments.ratingChess") : t("print.columns.rating")}
            </th>
            {sheet.header.mixedGames && (
              <th className={`${th} ${num}`}>{t("tournaments.ratingCheckers")}</th>
            )}
            <th className={th}>{t("print.columns.city")}</th>
            <th className={th}>{t("print.columns.club")}</th>
            <th className={`${th} ${num}`}>{t("print.columns.birthYear")}</th>
          </tr>
        </thead>
        <tbody>
          {sheet.lines.map((l) => {
            const note = withdrawalNote(l, p);
            return (
              <tr key={l.player.id}>
                <td className={`${td} ${num}`}>{l.player.startNumber}</td>
                <td className={td}>
                  <PlayerName player={l.player} />
                  {note && <span className="ml-2 text-[9pt]">({note})</span>}
                </td>
                {fide && <td className={`${td} ${num}`}>{l.fideId ?? ""}</td>}
                <td className={`${td} ${num}`}>{l.player.rating ?? ""}</td>
                {sheet.header.mixedGames && (
                  <td className={`${td} ${num}`}>{l.player.checkersRating ?? ""}</td>
                )}
                <td className={td}>{l.player.city ?? ""}</td>
                <td className={td}>{l.player.club ?? ""}</td>
                <td className={`${td} ${num}`}>{l.birthYear ?? ""}</td>
              </tr>
            );
          })}
        </tbody>
      </table>
      <p className="mt-3 text-[9pt]">{t("print.playerCount", { count: sheet.lines.length })}</p>
    </>
  );
}
