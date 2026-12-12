import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { commands, type Language } from "@/lib/bindings";
import { INTL_LOCALE, pickInitialLanguage } from "@/lib/language";

const languageKey = ["settings", "language"] as const;

function applyLanguage(i18n: { changeLanguage: (lng: string) => unknown }, language: Language) {
  void i18n.changeLanguage(language);
  document.documentElement.lang = INTL_LOCALE[language].slice(0, 2);
}

/**
 * The UI language: the saved one, or on first launch the system language
 * (if lt/en, else Lithuanian), which is then saved.
 */
export function useLanguage() {
  const { i18n } = useTranslation();
  return useQuery({
    queryKey: languageKey,
    queryFn: async (): Promise<Language> => {
      let language = await commands.getLanguage();
      if (language === null) {
        language = pickInitialLanguage(navigator.languages);
        await commands.setLanguage(language);
      }
      applyLanguage(i18n, language);
      return language;
    },
    staleTime: Number.POSITIVE_INFINITY,
  });
}

export function useSetLanguage() {
  const { i18n } = useTranslation();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async (language: Language) => {
      await commands.setLanguage(language);
      return language;
    },
    onSuccess: (language) => {
      applyLanguage(i18n, language);
      queryClient.setQueryData(languageKey, language);
    },
  });
}
