import { X } from "lucide-react";
import { useId } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import {
  type Category,
  cityOptions,
  isActive,
  MAX_AGE_LIMIT,
  NO_CATEGORY,
  parseAgeLimit,
} from "../category";

const ALL = "all";
/** Prefix for city values, so a city can't be mistaken for "all". */
const CITY = "city:";

type Props = {
  players: readonly { city: string | null }[];
  value: Category;
  onChange: (category: Category) => void;
};

/** Shows only the players of a city, up to an age, or women/men. */
export function CategoryFilterBar({ players, value, onChange }: Props) {
  const { t } = useTranslation();
  const id = useId();
  const cities = cityOptions(value.city === null ? players : [{ city: value.city }, ...players]);
  return (
    <fieldset className="flex flex-wrap items-end gap-3">
      <legend className="sr-only">{t("standings.category.label")}</legend>
      <div className="grid gap-1.5">
        <Label htmlFor={`${id}-city`}>{t("standings.category.city")}</Label>
        <Select
          value={value.city === null ? ALL : CITY + value.city}
          onValueChange={(v) =>
            onChange({ ...value, city: v === ALL ? null : v.slice(CITY.length) })
          }
        >
          <SelectTrigger id={`${id}-city`} className="w-48" disabled={cities.length === 0}>
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={ALL}>{t("standings.category.allCities")}</SelectItem>
            {cities.map((city) => (
              <SelectItem key={city} value={CITY + city}>
                {city}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>
      <div className="grid gap-1.5">
        <Label htmlFor={`${id}-under`}>{t("standings.category.under")}</Label>
        <Input
          id={`${id}-under`}
          type="number"
          min={1}
          max={MAX_AGE_LIMIT}
          className="w-28"
          placeholder={t("standings.category.underPlaceholder")}
          title={t("standings.category.underHint")}
          value={value.under ?? ""}
          onChange={(e) => onChange({ ...value, under: parseAgeLimit(e.target.value) })}
        />
      </div>
      <div className="grid gap-1.5">
        <Label htmlFor={`${id}-sex`}>{t("standings.category.sex")}</Label>
        <Select
          value={value.sex ?? ALL}
          onValueChange={(v) =>
            onChange({ ...value, sex: v === "female" || v === "male" ? v : null })
          }
        >
          <SelectTrigger id={`${id}-sex`} className="w-36">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={ALL}>{t("standings.category.allSexes")}</SelectItem>
            <SelectItem value="female">{t("standings.category.sexOption.female")}</SelectItem>
            <SelectItem value="male">{t("standings.category.sexOption.male")}</SelectItem>
          </SelectContent>
        </Select>
      </div>
      {isActive(value) && (
        <Button variant="ghost" onClick={() => onChange(NO_CATEGORY)}>
          <X />
          {t("standings.category.clear")}
        </Button>
      )}
    </fieldset>
  );
}
