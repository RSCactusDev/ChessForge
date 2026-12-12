import { Search } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Input } from "@/components/ui/input";
import type { FideListPlayer_Serialize as FideListPlayer } from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { FIDE_SEARCH_MIN, useFideListInfo, useFideSearch, usePlayers } from "../queries";

/** Wait this long after the last key before searching. */
const DEBOUNCE_MS = 250;

type Props = {
  /** Called with the chosen player, to fill in the form. */
  onPick: (player: FideListPlayer) => void;
};

/** Search box over the imported FIDE rating list, for the Add player form. */
export function FideSearch({ onPick }: Props) {
  const { t } = useTranslation();
  const info = useFideListInfo();
  const players = usePlayers();
  const [text, setText] = useState("");
  const [query, setQuery] = useState("");
  const [picked, setPicked] = useState<number | null>(null);

  useEffect(() => {
    const timer = setTimeout(() => setQuery(text), DEBOUNCE_MS);
    return () => clearTimeout(timer);
  }, [text]);
  const results = useFideSearch(query);

  if (info.data === null) {
    return <p className="text-muted-foreground text-sm">{t("players.fide.noListYet")}</p>;
  }
  const inList = new Set((players.data ?? []).map((p) => p.details.fideId));
  const searching = query.trim().length >= FIDE_SEARCH_MIN;

  return (
    <div className="grid gap-2">
      <div className="relative">
        <Search className="absolute top-2.5 left-2.5 size-4 text-muted-foreground" aria-hidden />
        <Input
          type="search"
          className="pl-8"
          autoComplete="off"
          placeholder={t("players.fide.searchPlaceholder")}
          aria-label={t("players.fide.searchPlaceholder")}
          value={text}
          onChange={(e) => setText(e.target.value)}
        />
      </div>
      {results.isError && (
        <p role="alert" className="text-destructive text-sm">
          {errorMessage(t, results.error)}
        </p>
      )}
      {searching && results.data?.length === 0 && (
        <p className="text-muted-foreground text-sm">{t("players.fide.noMatches")}</p>
      )}
      {searching && results.data && results.data.length > 0 && (
        <ul
          className="max-h-56 overflow-y-auto rounded-md border text-sm"
          aria-label={t("players.fide.results")}
        >
          {results.data.map((p) => {
            const already = inList.has(p.fideId);
            return (
              <li key={p.fideId}>
                <button
                  type="button"
                  disabled={already}
                  onClick={() => {
                    setPicked(p.fideId);
                    onPick(p);
                  }}
                  className="flex w-full flex-wrap items-baseline gap-x-2 px-3 py-1.5 text-left hover:bg-accent disabled:cursor-not-allowed disabled:opacity-60 aria-pressed:bg-accent"
                  aria-pressed={picked === p.fideId}
                >
                  <span className="font-medium">
                    {p.title && <span className="mr-1">{p.title}</span>}
                    {p.firstName ? `${p.surname}, ${p.firstName}` : p.surname}
                  </span>
                  <span className="text-muted-foreground tabular-nums">
                    {[
                      p.federation,
                      p.fideId,
                      p.birthYear,
                      t("players.fide.ratings", {
                        standard: p.standardRating ?? "–",
                        rapid: p.rapidRating ?? "–",
                        blitz: p.blitzRating ?? "–",
                      }),
                    ]
                      .filter((v) => v !== null && v !== "")
                      .join(" · ")}
                  </span>
                  {p.inactive && (
                    <span className="text-muted-foreground text-xs">
                      {t("players.fide.inactive")}
                    </span>
                  )}
                  {already && (
                    <span className="text-warning text-xs">{t("players.fide.alreadyInList")}</span>
                  )}
                </button>
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}
