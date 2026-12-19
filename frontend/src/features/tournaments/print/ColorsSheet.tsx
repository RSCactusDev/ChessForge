import type { PrintT } from "@/components/print/usePrintT";
import type { ColorsSheet_Serialize as Sheet } from "@/lib/bindings";
import { ColorMark } from "../components/ColorMark";
import { num, PlayerName, td, th } from "./cells";
import { PrintHeader } from "./PrintHeader";

/** Each player's colors round by round; runs of three or more shaded. */
export function ColorsSheet({ sheet, p }: { sheet: Sheet; p: PrintT }) {
  const { t } = p;
  const rounds = Array.from({ length: sheet.rounds }, (_, i) => i + 1);
  const cycleStart = (round: number) =>
    sheet.cycle > 0 && round === sheet.cycle + 1 ? "border-l-2 border-l-black" : "";
  // Narrow, centred round columns with a line between them, like the crosstable;
  // the table is only as wide as its names, not the page.
  const roundHead =
    "w-7 border-black border-b border-l border-l-gray-400 px-0 py-1 text-center font-semibold";
  const roundCell = "w-7 border-gray-400 border-b border-l px-0 py-0.5 text-center align-middle";
  const countHead = "w-8 border-black border-b px-1.5 py-1 text-right font-semibold";
  return (
    <>
      <PrintHeader header={sheet.header} title={t("print.kinds.colors")} p={p} />
      {sheet.rounds === 0 ? (
        <p>{t("standings.colors.none")}</p>
      ) : (
        <>
          <table>
            <thead>
              <tr>
                <th className={`${th} ${num} w-8`}>{t("print.columns.startNumber")}</th>
                <th className={th}>{t("print.columns.name")}</th>
                {rounds.map((r) => (
                  <th key={r} className={`${roundHead} ${cycleStart(r)}`}>
                    {r}
                  </th>
                ))}
                <th className={`${countHead} border-l border-l-gray-400`}>
                  {t("standings.colors.whites")}
                </th>
                <th className={countHead}>{t("standings.colors.blacks")}</th>
              </tr>
            </thead>
            <tbody>
              {sheet.lines.map((l) => (
                <tr key={l.player.id}>
                  <td className={`${td} ${num}`}>{l.player.startNumber}</td>
                  <td className={`${td} whitespace-nowrap pr-6`}>
                    <PlayerName player={l.player} />
                  </td>
                  {l.cells.map((c) => (
                    <td
                      key={c.round}
                      className={[
                        roundCell,
                        cycleStart(c.round),
                        c.forfeit ? "opacity-40" : "",
                        c.inLongRun ? "bg-gray-300 font-bold" : "",
                      ].join(" ")}
                    >
                      <ColorMark color={c.color} />
                      {c.checkers && (
                        <sup className="text-[6pt]">{t("standings.checkersMark")}</sup>
                      )}
                    </td>
                  ))}
                  <td className={`${td} ${num} border-l border-l-gray-400`}>{l.whites}</td>
                  <td className={`${td} ${num}`}>{l.blacks}</td>
                </tr>
              ))}
            </tbody>
          </table>
          <p className="mt-3 text-[9pt]">
            <ColorMark color="white" /> {t("print.colorsKey.white")}, <ColorMark color="black" />{" "}
            {t("print.colorsKey.black")}
          </p>
          <p className="text-[9pt]">{t("print.colorsKey.rest")}</p>
          {sheet.header.mixedGames && <p className="text-[9pt]">{t("standings.checkersLegend")}</p>}
        </>
      )}
    </>
  );
}
