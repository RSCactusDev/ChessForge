import { Text, View } from "@react-pdf/renderer";
import { PdfStar, PdfTrophy } from "@/components/print/pdf/Decor";
import { pdfStyles } from "@/components/print/pdf/styles";
import type { PrintT } from "@/components/print/usePrintT";
import type { PrintHeader, PrintPlayer_Serialize as PrintPlayer } from "@/lib/bindings";
import { displayName } from "@/lib/names";
import { formatDateRange } from "../../lib";

/** Tournament name, place, dates and time control, then the printout's title. */
export function PdfHeader({ header, title, p }: { header: PrintHeader; title: string; p: PrintT }) {
  const details = [
    header.place,
    formatDateRange(header.startDate, header.endDate, p.locale),
    [
      header.chess960 && p.t("tournaments.game.chess960"),
      p.t(`tournaments.timeControl.${header.timeControl}`),
      header.timeControlText,
    ]
      .filter(Boolean)
      .join(", "),
  ].filter(Boolean);
  const s = pdfStyles(p.template);
  if (p.template === "charming") {
    return (
      <View style={[s.header, { flexDirection: "row", alignItems: "center", gap: 9 }]}>
        <PdfTrophy size={34} />
        <View style={{ flex: 1 }}>
          <Text style={s.name}>{header.name}</Text>
          <Text style={s.details}>{details.join(" · ")}</Text>
          <View style={{ flexDirection: "row", alignItems: "center", gap: 4, marginTop: 6 }}>
            <PdfStar side={0} />
            <Text style={[s.title, { marginTop: 0 }]}>{title}</Text>
            <PdfStar side={1} />
          </View>
        </View>
      </View>
    );
  }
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
