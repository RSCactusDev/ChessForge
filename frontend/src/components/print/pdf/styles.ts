import { StyleSheet } from "@react-pdf/renderer";
import type { PrintTemplate } from "@/lib/bindings";
import { PDF_FONT, PDF_FONT_CHARMING } from "./fonts";

const classical = {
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
} as const;

type Sheet = { [K in keyof typeof classical]: Record<string, string | number> };

/** Modern: a blue accent band, a dark column header and lighter row lines. */
const modern: Sheet = {
  ...classical,
  header: {
    borderLeftWidth: 4,
    borderLeftColor: "#1d4ed8",
    borderRadius: 3,
    backgroundColor: "#eef2ff",
    paddingVertical: 7,
    paddingHorizontal: 10,
    marginBottom: 10,
  },
  title: { ...classical.title, color: "#1e3a8a" },
  headRow: { flexDirection: "row", backgroundColor: "#1e3a8a" },
  th: { ...classical.th, color: "#fff" },
  row: { ...classical.row, borderBottomColor: "#cbd5e1" },
};

/** Charming: Nunito, a rounded pastel heading box, green column header. */
const charming: Sheet = {
  ...classical,
  page: { ...classical.page, fontFamily: PDF_FONT_CHARMING },
  header: {
    borderWidth: 1.5,
    borderColor: "#86efac",
    borderRadius: 10,
    backgroundColor: "#fff7e6",
    paddingVertical: 8,
    paddingHorizontal: 11,
    marginBottom: 10,
  },
  title: { ...classical.title, color: "#15803d" },
  headRow: {
    flexDirection: "row",
    backgroundColor: "#dcfce7",
    borderBottomWidth: 1.5,
    borderBottomColor: "#86efac",
  },
  th: { ...classical.th, color: "#14532d" },
  row: { ...classical.row, borderBottomColor: "#f5dcc0" },
};

/** The classical styles (alignment and other template-free styles come from here too). */
export const s = StyleSheet.create(classical);

const SHEETS = {
  classical: s,
  modern: StyleSheet.create(modern),
  charming: StyleSheet.create(charming),
} as const satisfies Record<PrintTemplate, unknown>;

/** The PDF styles of a print template (the print view's CSS in index.css matches). */
export function pdfStyles(template: PrintTemplate | undefined): typeof s {
  return SHEETS[template ?? "classical"] as typeof s;
}
