import { Text, View } from "@react-pdf/renderer";
import type { PrintHeader, PrintPlayer_Serialize as PrintPlayer } from "@/lib/bindings";
import { displayName } from "@/lib/names";
import { formatDateRange } from "../../lib";
import type { PrintT } from "../usePrintT";
import { s } from "./styles";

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

/** "1 / 3" at the bottom of every page. */
export function PdfPageNumbers() {
  return (
    <Text
      style={s.footer}
      fixed
      render={({ pageNumber, totalPages }) => `${pageNumber} / ${totalPages}`}
    />
  );
}

/** "GM Surname, First name". */
export function playerName(player: PrintPlayer): string {
  return player.title ? `${player.title} ${displayName(player)}` : displayName(player);
}
