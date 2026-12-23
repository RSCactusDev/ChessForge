import type { PrintT } from "@/components/print/usePrintT";
import type {
  ResultSlips_Serialize as ResultSlips,
  ResultSlip_Serialize as Slip,
} from "@/lib/bindings";
import { PlayerName } from "./cells";
import { chunk, SLIPS_PER_PAGE, startPositionText } from "./lib";

type Props = { sheet: ResultSlips; p: PrintT };

/** Result slips, four to an A4 sheet, with dashed cut lines. */
export function SlipsSheet({ sheet, p }: Props) {
  const { t } = p;
  if (sheet.slips.length === 0) return <p>{t("print.noSlips")}</p>;
  const pages = chunk(sheet.slips, SLIPS_PER_PAGE);
  return (
    <>
      {pages.map((slips, i) => (
        <div
          key={slips[0]?.board ?? i}
          className={`grid h-[270mm] grid-cols-2 grid-rows-2 ${i < pages.length - 1 ? "print-page-break" : ""}`}
        >
          {slips.map((slip) => (
            <SlipCard key={slip.board} slip={slip} sheet={sheet} p={p} />
          ))}
        </div>
      ))}
    </>
  );
}

function SlipCard({ slip, sheet, p: { t } }: { slip: Slip; sheet: ResultSlips; p: PrintT }) {
  return (
    <section className="flex flex-col gap-3 border border-gray-500 border-dashed p-5">
      <div>
        <p className="text-[9pt]">{sheet.header.name}</p>
        <p className="font-semibold text-[13pt]">
          {t("print.slip.title")} · {t("print.round", { number: sheet.round })} ·{" "}
          {t("print.slip.board", { board: slip.board })}
          {sheet.header.mixedGames &&
            ` · ${t(`tournaments.game.${slip.checkers ? "checkers" : "chess"}`)}`}
        </p>
        {sheet.startPosition && (
          <p className="text-[10pt]">{startPositionText(sheet.startPosition, t)}</p>
        )}
      </div>
      <dl className="grid gap-2">
        <div>
          <dt className="text-[9pt]">{t("print.slip.white")}</dt>
          <dd className="font-semibold">
            {slip.white.startNumber}. <PlayerName player={slip.white} />
          </dd>
        </div>
        <div>
          <dt className="text-[9pt]">{t("print.slip.black")}</dt>
          <dd className="font-semibold">
            {slip.black.startNumber}. <PlayerName player={slip.black} />
          </dd>
        </div>
      </dl>
      <div>
        <p className="text-[9pt]">{t("print.slip.result")}</p>
        <p className="mt-1 flex justify-around font-semibold text-[16pt]">
          <span>1-0</span>
          <span>½-½</span>
          <span>0-1</span>
        </p>
      </div>
      <div className="mt-auto grid grid-cols-2 gap-6 text-[9pt]">
        <p className="border-black border-t pt-1">{t("print.slip.whiteSignature")}</p>
        <p className="border-black border-t pt-1">{t("print.slip.blackSignature")}</p>
      </div>
    </section>
  );
}
