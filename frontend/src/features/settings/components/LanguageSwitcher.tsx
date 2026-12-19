import { useTranslation } from "react-i18next";
import { Select, SelectContent, SelectItem, SelectTrigger } from "@/components/ui/select";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { errorMessage } from "@/lib/errors";
import { isLanguage, LANGUAGES } from "@/lib/language";
import { useLanguage, useSetLanguage } from "../queries";

/** LT / EN side by side, or with `compact` only the current one, opening a list. */
export function LanguageSwitcher({ compact = false }: { compact?: boolean }) {
  const { t } = useTranslation();
  const { data: language } = useLanguage();
  const setLanguage = useSetLanguage();

  if (compact) {
    return (
      <div className="grid justify-items-center gap-1">
        <Select
          value={language}
          disabled={setLanguage.isPending}
          onValueChange={(value) => {
            if (isLanguage(value) && value !== language) setLanguage.mutate(value);
          }}
        >
          <SelectTrigger
            size="sm"
            aria-label={t("header.language")}
            title={t("header.language")}
            className="size-8 justify-center p-0 font-medium text-xs [&>svg]:hidden"
          >
            {language ? t(`languages.${language}`) : ""}
          </SelectTrigger>
          <SelectContent position="popper" side="right" align="end">
            {LANGUAGES.map((lang) => (
              <SelectItem key={lang} value={lang}>
                {t(`languages.${lang}`)} – {t(`languages.${lang}Full`)}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
        {setLanguage.isError && (
          <span role="alert" className="text-destructive text-xs">
            {errorMessage(t, setLanguage.error)}
          </span>
        )}
      </div>
    );
  }

  return (
    <div className="flex items-center gap-2">
      {setLanguage.isError && (
        <span role="alert" className="text-destructive text-sm">
          {errorMessage(t, setLanguage.error)}
        </span>
      )}
      <ToggleGroup
        type="single"
        variant="outline"
        size="sm"
        aria-label={t("header.language")}
        value={language}
        disabled={setLanguage.isPending}
        onValueChange={(value) => {
          // Radix sends "" when the active item is clicked again; ignore it.
          if (isLanguage(value) && value !== language) setLanguage.mutate(value);
        }}
      >
        {LANGUAGES.map((lang) => (
          <ToggleGroupItem key={lang} value={lang} aria-label={t(`languages.${lang}Full`)}>
            {t(`languages.${lang}`)}
          </ToggleGroupItem>
        ))}
      </ToggleGroup>
    </div>
  );
}
