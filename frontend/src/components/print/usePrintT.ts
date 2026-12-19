import type { TFunction } from "i18next";
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { Language, PrintTemplate } from "@/lib/bindings";
import { INTL_LOCALE } from "@/lib/language";

/** A printout's language, number locale and look. */
export type PrintT = {
  t: TFunction;
  locale: string;
  /** The look; classical when absent. */
  template?: PrintTemplate;
};

/** Text and number locale for a printout in its own language, whatever the app's language. */
export function usePrintT(language: Language, template: PrintTemplate = "classical"): PrintT {
  const { i18n } = useTranslation();
  return useMemo(
    () => ({ t: i18n.getFixedT(language), locale: INTL_LOCALE[language], template }),
    [i18n, language, template],
  );
}
