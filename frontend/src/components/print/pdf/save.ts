// Loaded only when "Save as PDF" is clicked (the PDF code is large).

import notoRegular from "@expo-google-fonts/noto-sans/400Regular/NotoSans_400Regular.ttf?url";
import notoBold from "@expo-google-fonts/noto-sans/700Bold/NotoSans_700Bold.ttf?url";
import nunitoRegular from "@expo-google-fonts/nunito/400Regular/Nunito_400Regular.ttf?url";
import nunitoBold from "@expo-google-fonts/nunito/700Bold/Nunito_700Bold.ttf?url";
import type { DocumentProps } from "@react-pdf/renderer";
import { pdf } from "@react-pdf/renderer";
import { save } from "@tauri-apps/plugin-dialog";
import type { ReactElement } from "react";
import { commands } from "@/lib/bindings";
import { registerPdfFonts } from "./fonts";

/** Renders the PDF to bytes (`%PDF…`). */
export async function renderPdf(document: ReactElement<DocumentProps>): Promise<Uint8Array> {
  registerPdfFonts(
    { regular: notoRegular, bold: notoBold },
    { regular: nunitoRegular, bold: nunitoBold },
  );
  const blob = await pdf(document).toBlob();
  return new Uint8Array(await blob.arrayBuffer());
}

/**
 * Asks where to save, then writes the PDF there. Returns the chosen path, or
 * `null` if the arbiter cancelled the save dialog.
 */
export async function saveAsPdf(
  document: ReactElement<DocumentProps>,
  fileName: string,
  dialogTitle: string,
): Promise<string | null> {
  const path = await save({
    title: dialogTitle,
    defaultPath: fileName,
    filters: [{ name: "PDF", extensions: ["pdf"] }],
  });
  if (path === null) return null;
  const bytes = await renderPdf(document);
  await commands.savePdf(path, Array.from(bytes));
  return path;
}
