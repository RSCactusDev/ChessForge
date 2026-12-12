import type { PrintT } from "@/components/print/usePrintT";
import type { PrintHeader_Serialize as Header } from "@/lib/bindings";
import { formatDateRange } from "../lib";

type Props = { header: Header; title: string; p: PrintT };

/** Tournament name, place, dates and time control, then what this printout is. */
export function PrintHeader({ header, title, p: { t, locale } }: Props) {
  const details = [
    header.place,
    formatDateRange(header.startDate, header.endDate, locale),
    [t(`tournaments.timeControl.${header.timeControl}`), header.timeControlText]
      .filter(Boolean)
      .join(", "),
  ].filter(Boolean);
  return (
    <header className="mb-4 border-black border-b pb-2">
      <p className="font-semibold text-[13pt]">{header.name}</p>
      <p className="text-[9.5pt]">{details.join(" · ")}</p>
      <h1 className="mt-2 font-semibold text-[15pt]">{title}</h1>
    </header>
  );
}
