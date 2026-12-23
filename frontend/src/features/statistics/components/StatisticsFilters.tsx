import { useTranslation } from "react-i18next";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { GAME_KINDS, type StatisticsFilter } from "../lib";

type Props = {
  filter: StatisticsFilter;
  /** Years with games. */
  years: readonly number[];
  onChange: (filter: StatisticsFilter) => void;
};

/** Year and game: what the statistics count. */
export function StatisticsFilters({ filter, years, onChange }: Props) {
  const { t } = useTranslation();
  // The chosen year stays listed even if the chosen game wasn't played that year.
  const listed = [...new Set([...years, ...(filter.year === null ? [] : [filter.year])])].sort(
    (a, b) => b - a,
  );
  return (
    <div className="flex flex-wrap items-center gap-3">
      <Select
        value={filter.year === null ? "all" : String(filter.year)}
        onValueChange={(value) =>
          onChange({ ...filter, year: value === "all" ? null : Number(value) })
        }
      >
        <SelectTrigger aria-label={t("statistics.year")} className="w-40">
          <SelectValue />
        </SelectTrigger>
        <SelectContent position="popper">
          <SelectItem value="all">{t("statistics.allYears")}</SelectItem>
          {listed.map((year) => (
            <SelectItem key={year} value={String(year)}>
              {year}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      <ToggleGroup
        type="single"
        variant="outline"
        aria-label={t("statistics.game")}
        value={filter.game ?? "both"}
        onValueChange={(value) => {
          if (value === "both") onChange({ ...filter, game: null });
          const game = GAME_KINDS.find((g) => g === value);
          if (game) onChange({ ...filter, game });
        }}
      >
        {(["both", ...GAME_KINDS] as const).map((game) => (
          <ToggleGroupItem
            key={game}
            value={game}
            className="px-4 data-[state=on]:border-success data-[state=on]:bg-success data-[state=on]:font-semibold data-[state=on]:text-success-foreground data-[state=on]:hover:bg-success/90 data-[state=on]:hover:text-success-foreground"
          >
            {game === "both" ? t("statistics.bothGames") : t(`tournaments.game.${game}`)}
          </ToggleGroupItem>
        ))}
      </ToggleGroup>
    </div>
  );
}
