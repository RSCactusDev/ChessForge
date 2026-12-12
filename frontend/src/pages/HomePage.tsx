import { useTranslation } from "react-i18next";

export function HomePage() {
  const { t } = useTranslation();
  return (
    <section>
      <h1 className="mb-4 font-semibold text-2xl">{t("home.title")}</h1>
      <p className="text-muted-foreground">{t("home.empty")}</p>
    </section>
  );
}
