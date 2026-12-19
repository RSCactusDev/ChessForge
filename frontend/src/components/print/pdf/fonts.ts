import { Font } from "@react-pdf/renderer";

export const PDF_FONT = "Noto Sans";
/** The charming template's rounded font. */
export const PDF_FONT_CHARMING = "Nunito";

type Urls = { regular: string; bold: string };

const registered = new Set<string>();

function register(family: string, urls: Urls) {
  if (registered.has(family)) return;
  Font.register({
    family,
    fonts: [
      { src: urls.regular, fontWeight: 400 },
      { src: urls.bold, fontWeight: 700 },
    ],
  });
  registered.add(family);
}

/**
 * Registers Noto Sans and, when given, Nunito (both OFL; cover ą č ę ė į š ų ū ž,
 * ½ and −) for PDFs. `urls` are file URLs in the app, or file paths in tests.
 */
export function registerPdfFonts(urls: Urls, charming?: Urls) {
  register(PDF_FONT, urls);
  if (charming) register(PDF_FONT_CHARMING, charming);
  // Names and headings are never hyphenated.
  Font.registerHyphenationCallback((word) => [word]);
}
