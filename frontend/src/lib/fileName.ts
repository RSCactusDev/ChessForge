/** A file name from `parts` joined with " - ", safe on macOS and Windows. */
export function safeFileName(parts: readonly string[], extension: string): string {
  const name = parts
    .map((part) => part.trim())
    .filter(Boolean)
    .join(" - ")
    // Characters that aren't allowed in file names on macOS or Windows.
    .replace(/[/\\:*?"<>|]/g, "-")
    .replace(/\s+/g, " ")
    .trim();
  return `${name || "ChessForge"}.${extension}`;
}

/** A safe PDF file name: "Vilniaus taurė - Rato poros - 3 ratas.pdf". */
export function pdfFileName(parts: readonly string[]): string {
  return safeFileName(parts, "pdf");
}
