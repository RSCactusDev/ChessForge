import { Text, View } from "@react-pdf/renderer";
import { s } from "@/components/print/pdf/styles";
import type { PrintT } from "@/components/print/usePrintT";
import type { PrintHeader, PrintPlayer_Serialize as PrintPlayer } from "@/lib/bindings";
import { displayName } from "@/lib/names";
import { formatDateRange } from "../../lib";

/** Tournament name, place, dates and time control, then the printout's title. */
export function PdfHeader({ header, title, p }: { header: PrintHeader; title: string; p: PrintT }) {
  const details = [
    header.place,
    formatDateRange(header.startDate, header.endDate, p.locale),
    [p.t(`tournaments.timeControl.${header.timeControl}`), header.timeControlText]
      .filter(Boolean)
      .join(", "),
  ].filter(Boolean);
  return (
    <View style={s.header}>
      <Text style={s.name}>{header.name}</Text>
      <Text style={s.details}>{details.join(" · ")}</Text>
      <Text style={s.title}>{title}</Text>
    </View>
  );
}

export { PdfPageNumbers } from "@/components/print/pdf/PdfPageNumbers";

/** "GM Surname, First name". */
export function playerName(player: PrintPlayer): string {
  return player.title ? `${player.title} ${displayName(player)}` : displayName(player);
}
