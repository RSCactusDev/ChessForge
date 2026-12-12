import { useTranslation } from "react-i18next";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { errorMessage } from "@/lib/errors";
import { isLanguage, LANGUAGES } from "@/lib/language";
import { useLanguage, useSetLanguage } from "../queries";

export function LanguageSwitcher() {
  const { t } = useTranslation();
  const { data: language } = useLanguage();
  const setLanguage = useSetLanguage();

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
