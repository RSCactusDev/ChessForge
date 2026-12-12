import { useState } from "react";
import { useTranslation } from "react-i18next";
import { BackLink } from "@/components/BackLink";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { LocalPrintButton } from "@/features/local-ratings/components/LocalPrintButton";
import { LocalRatingsTable } from "@/features/local-ratings/components/LocalRatingsTable";
import { StartRatingSetting } from "@/features/local-ratings/components/StartRatingSetting";
import { TIME_CONTROLS } from "@/features/local-ratings/lib";
import { useLocalRatings } from "@/features/local-ratings/queries";
import { useLanguage } from "@/features/settings/queries";
import type { TimeControl } from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { INTL_LOCALE } from "@/lib/language";

export function LocalRatingsPage() {
  const { t } = useTranslation();
  const { data: language = "lt" } = useLanguage();
  const ratings = useLocalRatings();
  const [timeControl, setTimeControl] = useState<TimeControl>("standard");
  const lines = ratings.data?.[timeControl] ?? [];

  return (
    <section className="grid gap-5">
      <BackLink to="/players">{t("localRatings.back")}</BackLink>
      <div className="grid gap-1">
        <h1 className="font-semibold text-2xl">{t("localRatings.title")}</h1>
        <p className="max-w-3xl text-muted-foreground text-sm">{t("localRatings.intro")}</p>
      </div>

      <div className="flex flex-wrap items-end justify-between gap-4">
        <ToggleGroup
          type="single"
          variant="outline"
          aria-label={t("localRatings.timeControl")}
          value={timeControl}
          onValueChange={(value) => {
            const found = TIME_CONTROLS.find((tc) => tc === value);
            if (found) setTimeControl(found);
          }}
        >
          {TIME_CONTROLS.map((tc) => (
            <ToggleGroupItem key={tc} value={tc} className="px-3">
              {t(`tournaments.timeControl.${tc}`)}
            </ToggleGroupItem>
          ))}
        </ToggleGroup>
        <StartRatingSetting />
      </div>

      {ratings.isPending && <p className="text-muted-foreground">{t("app.loading")}</p>}
      {ratings.isError && (
        <p role="alert" className="text-destructive">
          {errorMessage(t, ratings.error)}
        </p>
      )}
      {ratings.data &&
        (lines.length === 0 ? (
          <p className="text-muted-foreground">{t("localRatings.empty")}</p>
        ) : (
          <div className="grid gap-3">
            <div className="flex justify-end">
              <LocalPrintButton timeControl={timeControl} />
            </div>
            <LocalRatingsTable lines={lines} locale={INTL_LOCALE[language]} />
          </div>
        ))}
    </section>
  );
}
