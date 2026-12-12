import { Font } from "@react-pdf/renderer";

export const PDF_FONT = "Noto Sans";

let registered = false;

/**
 * Registers Noto Sans (OFL; covers ą č ę ė į š ų ū ž, ½ and −) for PDFs.
 * `urls` are file URLs in the app, or file paths in tests.
 */
export function registerPdfFonts(urls: { regular: string; bold: string }) {
  if (registered) return;
  Font.register({
    family: PDF_FONT,
    fonts: [
      { src: urls.regular, fontWeight: 400 },
      { src: urls.bold, fontWeight: 700 },
    ],
  });
  // Names and headings are never hyphenated.
  Font.registerHyphenationCallback((word) => [word]);
  registered = true;
}
