import type { Theme } from "@/lib/bindings";

export const DEFAULT_THEME: Theme = "dark";

/** The other theme, for the toggle button. */
export function otherTheme(theme: Theme): Theme {
  return theme === "dark" ? "light" : "dark";
}

/** Shows a theme: the `dark` class on <html> switches the colors (see index.css). */
export function applyTheme(
  theme: Theme,
  root: { classList: DOMTokenList } = document.documentElement,
) {
  root.classList.toggle("dark", theme === "dark");
}
