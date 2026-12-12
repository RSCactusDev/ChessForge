import { StyleSheet } from "@react-pdf/renderer";
import { PDF_FONT } from "./fonts";

export const s = StyleSheet.create({
  page: { fontFamily: PDF_FONT, fontSize: 9.5, padding: 32, paddingBottom: 40, color: "#000" },
  header: { borderBottomWidth: 1, borderBottomColor: "#000", paddingBottom: 6, marginBottom: 10 },
  name: { fontSize: 13, fontWeight: 700 },
  details: { fontSize: 8.5, marginTop: 2 },
  title: { fontSize: 14, fontWeight: 700, marginTop: 6 },
  row: { flexDirection: "row", borderBottomWidth: 0.5, borderBottomColor: "#999" },
  headRow: { flexDirection: "row", borderBottomWidth: 1, borderBottomColor: "#000" },
  th: { fontWeight: 700, paddingVertical: 3, paddingHorizontal: 3 },
  td: { paddingVertical: 2.5, paddingHorizontal: 3 },
  right: { textAlign: "right" },
  center: { textAlign: "center" },
  bold: { fontWeight: 700 },
  note: { fontSize: 8, marginTop: 8 },
  footer: { position: "absolute", bottom: 18, right: 32, fontSize: 7.5, color: "#555" },
});
