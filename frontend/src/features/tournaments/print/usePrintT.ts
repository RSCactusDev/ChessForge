import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { Language } from "@/lib/bindings";
import { INTL_LOCALE } from "@/lib/language";

/** Text and number locale for a printout in its own language, whatever the app's language. */
export function usePrintT(language: Language) {
  const { i18n } = useTranslation();
  return useMemo(
    () => ({ t: i18n.getFixedT(language), locale: INTL_LOCALE[language] }),
    [i18n, language],
  );
}

export type PrintT = ReturnType<typeof usePrintT>;
