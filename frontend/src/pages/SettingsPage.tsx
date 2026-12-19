import { useTranslation } from "react-i18next";
import { useSetShowMedals, useShowMedals } from "@/features/settings/queries";
import { errorMessage } from "@/lib/errors";

export function SettingsPage() {
  const { t } = useTranslation();
  const showMedals = useShowMedals();
  const setShowMedals = useSetShowMedals();

  return (
    <section className="grid gap-5">
      <h1 className="font-semibold text-2xl">{t("settings.title")}</h1>

      <section className="grid max-w-2xl gap-3 rounded-lg border p-4" aria-labelledby="appearance">
        <h2 id="appearance" className="font-medium text-lg">
          {t("settings.appearance")}
        </h2>
        <label className="flex cursor-pointer items-start gap-3">
          <input
            type="checkbox"
            className="mt-0.5 size-4 accent-primary"
            checked={showMedals.data ?? false}
            disabled={showMedals.isPending || setShowMedals.isPending}
            onChange={(e) => setShowMedals.mutate(e.target.checked)}
          />
          <span className="grid gap-0.5">
            <span className="text-sm">{t("settings.showMedals")}</span>
            <span className="text-muted-foreground text-sm">{t("settings.showMedalsHint")}</span>
          </span>
        </label>
        {setShowMedals.error && (
          <p role="alert" className="text-destructive text-sm">
            {errorMessage(t, setShowMedals.error)}
          </p>
        )}
      </section>
    </section>
  );
}
