import type { HighlightColor, Theme } from "@/lib/bindings";

export const DEFAULT_THEME: Theme = "light";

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

/**
 * Shows the highlight color: `data-highlight` on <html> swaps the color of selected
 * buttons, closed rounds and similar marks (see index.css; green needs nothing).
 */
export function applyHighlight(
  color: HighlightColor,
  root: { dataset: DOMStringMap } = document.documentElement,
) {
  root.dataset.highlight = color;
}
