import type { Language, TimeControl } from "@/lib/bindings";
import { isLanguage } from "@/lib/language";
import { TIME_CONTROLS } from "../lib";

export type LocalPrintOptions = { language: Language; timeControl: TimeControl; history: boolean };

/** The route of the local rating list printout. */
export function localPrintPath(o: LocalPrintOptions): string {
  const search = new URLSearchParams({ lang: o.language, tc: o.timeControl });
  if (o.history) search.set("history", "1");
  return `/print/local-ratings?${search}`;
}

export function parseLocalPrintOptions(
  search: URLSearchParams,
  appLanguage: Language,
): LocalPrintOptions {
  const lang = search.get("lang") ?? "";
  return {
    language: isLanguage(lang) ? lang : appLanguage,
    timeControl: TIME_CONTROLS.find((tc) => tc === search.get("tc")) ?? "standard",
    history: search.get("history") === "1",
  };
}
