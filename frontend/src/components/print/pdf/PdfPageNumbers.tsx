import { Text } from "@react-pdf/renderer";
import { s } from "./styles";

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
