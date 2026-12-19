import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import {
  commands,
  type HighlightColor,
  type Language,
  type MenuLayout,
  type PrintTemplate,
  type Theme,
} from "@/lib/bindings";
import { INTL_LOCALE, pickInitialLanguage } from "@/lib/language";
import { applyHighlight, applyTheme } from "@/lib/theme";

const languageKey = ["settings", "language"] as const;
const themeKey = ["settings", "theme"] as const;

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

/** The color theme: the saved one, light until one is chosen. */
export function useTheme() {
  return useQuery({
    queryKey: themeKey,
    queryFn: async (): Promise<Theme> => {
      const theme = await commands.getTheme();
      applyTheme(theme);
      return theme;
    },
    staleTime: Number.POSITIVE_INFINITY,
  });
}

export function useSetTheme() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async (theme: Theme) => {
      await commands.setTheme(theme);
      return theme;
    },
    onSuccess: (theme) => {
      applyTheme(theme);
      queryClient.setQueryData(themeKey, theme);
    },
  });
}

const showMedalsKey = ["settings", "showMedals"] as const;

/** Whether the final standings show medals for the first three places (off by default). */
export function useShowMedals() {
  return useQuery({
    queryKey: showMedalsKey,
    queryFn: () => commands.getShowMedals(),
    staleTime: Number.POSITIVE_INFINITY,
  });
}

export function useSetShowMedals() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async (show: boolean) => {
      await commands.setShowMedals(show);
      return show;
    },
    onSuccess: (show) => queryClient.setQueryData(showMedalsKey, show),
  });
}

const printTemplateKey = ["settings", "printTemplate"] as const;

/** The printout template last chosen (classical until one is). */
export function usePrintTemplate() {
  return useQuery({
    queryKey: printTemplateKey,
    queryFn: () => commands.getPrintTemplate(),
    staleTime: Number.POSITIVE_INFINITY,
  });
}

export function useSetPrintTemplate() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async (template: PrintTemplate) => {
      await commands.setPrintTemplate(template);
      return template;
    },
    onSuccess: (template) => queryClient.setQueryData(printTemplateKey, template),
  });
}

const menuLayoutKey = ["settings", "menuLayout"] as const;

/** Where the main menu sits: across the top (default) or down the left. */
export function useMenuLayout() {
  return useQuery({
    queryKey: menuLayoutKey,
    queryFn: () => commands.getMenuLayout(),
    staleTime: Number.POSITIVE_INFINITY,
  });
}

export function useSetMenuLayout() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async (layout: MenuLayout) => {
      await commands.setMenuLayout(layout);
      return layout;
    },
    onSuccess: (layout) => queryClient.setQueryData(menuLayoutKey, layout),
  });
}

const highlightKey = ["settings", "highlightColor"] as const;

/** The color of what is selected: green (default) or blue. */
export function useHighlightColor() {
  return useQuery({
    queryKey: highlightKey,
    queryFn: async (): Promise<HighlightColor> => {
      const color = await commands.getHighlightColor();
      applyHighlight(color);
      return color;
    },
    staleTime: Number.POSITIVE_INFINITY,
  });
}

export function useSetHighlightColor() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async (color: HighlightColor) => {
      await commands.setHighlightColor(color);
      return color;
    },
    onSuccess: (color) => {
      applyHighlight(color);
      queryClient.setQueryData(highlightKey, color);
    },
  });
}
