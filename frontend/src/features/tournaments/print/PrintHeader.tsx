import { Star, Trophy } from "@/components/print/Decor";
import type { PrintT } from "@/components/print/usePrintT";
import type { PrintHeader_Serialize as Header } from "@/lib/bindings";
import { formatDateRange } from "../lib";

type Props = { header: Header; title: string; p: PrintT };

/** Tournament name, place, dates and time control, then what this printout is. */
export function PrintHeader({ header, title, p: { t, locale, template } }: Props) {
  const details = [
    header.place,
    formatDateRange(header.startDate, header.endDate, locale),
    [
      header.chess960 && t("tournaments.game.chess960"),
      t(`tournaments.timeControl.${header.timeControl}`),
      header.timeControlText,
    ]
      .filter(Boolean)
      .join(", "),
  ].filter(Boolean);
  const charming = template === "charming";
  return (
    <header className="mb-4 flex items-center gap-3 border-black border-b pb-2">
      {charming && <Trophy className="size-12 shrink-0" />}
      <div>
        <p className="font-semibold text-[13pt]">{header.name}</p>
        <p className="text-[9.5pt]">{details.join(" · ")}</p>
        <h1 className="mt-2 font-semibold text-[15pt]">
          {charming && <Star side={0} />}
          {charming ? <span className="mx-1.5">{title}</span> : title}
          {charming && <Star side={1} />}
        </h1>
      </div>
    </header>
  );
}
