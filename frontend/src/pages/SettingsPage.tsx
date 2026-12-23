import { useTranslation } from "react-i18next";
import { PRINT_TEMPLATES } from "@/components/print/template";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { LanguageSwitcher } from "@/features/settings/components/LanguageSwitcher";
import {
  useHighlightColor,
  useMenuLayout,
  usePrintTemplate,
  useSetHighlightColor,
  useSetMenuLayout,
  useSetPrintTemplate,
  useSetShowMedals,
  useShowMedals,
} from "@/features/settings/queries";
import { errorMessage } from "@/lib/errors";

/** The dot on each selection color button; black has a ring so it shows on dark. */
const HIGHLIGHT_DOT = {
  green: "bg-green-600",
  blue: "bg-blue-600",
  black: "bg-black ring-1 ring-white/70",
} as const;

export function SettingsPage() {
  const { t } = useTranslation();
  const showMedals = useShowMedals();
  const setShowMedals = useSetShowMedals();
  const template = usePrintTemplate();
  const setTemplate = useSetPrintTemplate();
  const current = template.data ?? "classical";
  const menu = useMenuLayout();
  const setMenu = useSetMenuLayout();
  const menuLayout = menu.data ?? "verticalIcons";
  const highlight = useHighlightColor();
  const setHighlight = useSetHighlightColor();

  return (
    <section className="grid gap-5">
      <h1 className="font-semibold text-2xl">{t("settings.title")}</h1>

      <section className="grid max-w-2xl gap-3 rounded-lg border p-4" aria-labelledby="language">
        <h2 id="language" className="font-medium text-lg">
          {t("settings.language")}
        </h2>
        <div className="w-fit">
          <LanguageSwitcher />
        </div>
        <p className="text-muted-foreground text-sm">{t("settings.languageHint")}</p>
      </section>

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
        <div className="grid gap-1.5">
          <span id="menu-layout-label" className="text-sm">
            {t("settings.menuLayout")}
          </span>
          <ToggleGroup
            type="single"
            variant="outline"
            aria-labelledby="menu-layout-label"
            className="w-fit"
            value={menuLayout}
            disabled={menu.isPending || setMenu.isPending}
            onValueChange={(value) => {
              if (value === "horizontal" || value === "vertical" || value === "verticalIcons")
                setMenu.mutate(value);
            }}
          >
            {(["horizontal", "vertical", "verticalIcons"] as const).map((l) => (
              <ToggleGroupItem
                key={l}
                value={l}
                className="px-4 data-[state=on]:border-success data-[state=on]:bg-success data-[state=on]:font-semibold data-[state=on]:text-success-foreground data-[state=on]:hover:bg-success/90 data-[state=on]:hover:text-success-foreground"
              >
                {t(`settings.menu.${l}`)}
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
          <p className="text-muted-foreground text-sm">{t(`settings.menu.${menuLayout}Hint`)}</p>
        </div>
        <div className="grid gap-1.5">
          <span id="highlight-label" className="text-sm">
            {t("settings.highlight")}
          </span>
          <ToggleGroup
            type="single"
            variant="outline"
            aria-labelledby="highlight-label"
            className="w-fit"
            value={highlight.data ?? "green"}
            disabled={highlight.isPending || setHighlight.isPending}
            onValueChange={(value) => {
              if (value === "green" || value === "blue" || value === "black")
                setHighlight.mutate(value);
            }}
          >
            {(["green", "blue", "black"] as const).map((c) => (
              <ToggleGroupItem
                key={c}
                value={c}
                className="px-4 data-[state=on]:border-success data-[state=on]:bg-success data-[state=on]:font-semibold data-[state=on]:text-success-foreground data-[state=on]:hover:bg-success/90 data-[state=on]:hover:text-success-foreground"
              >
                <span aria-hidden className={`size-3 rounded-full ${HIGHLIGHT_DOT[c]}`} />
                {t(`settings.highlightColor.${c}`)}
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
          <p className="text-muted-foreground text-sm">{t("settings.highlightHint")}</p>
        </div>
        {setHighlight.error && (
          <p role="alert" className="text-destructive text-sm">
            {errorMessage(t, setHighlight.error)}
          </p>
        )}
        {setMenu.error && (
          <p role="alert" className="text-destructive text-sm">
            {errorMessage(t, setMenu.error)}
          </p>
        )}
        {setShowMedals.error && (
          <p role="alert" className="text-destructive text-sm">
            {errorMessage(t, setShowMedals.error)}
          </p>
        )}
      </section>

      <section className="grid max-w-2xl gap-3 rounded-lg border p-4" aria-labelledby="printing">
        <h2 id="printing" className="font-medium text-lg">
          {t("settings.printing")}
        </h2>
        <div className="grid gap-1.5">
          <span id="print-template-label" className="text-sm">
            {t("print.template.label")}
          </span>
          <ToggleGroup
            type="single"
            variant="outline"
            aria-labelledby="print-template-label"
            className="w-fit"
            value={current}
            disabled={template.isPending || setTemplate.isPending}
            onValueChange={(value) => {
              const chosen = PRINT_TEMPLATES.find((tpl) => tpl === value);
              if (chosen) setTemplate.mutate(chosen);
            }}
          >
            {PRINT_TEMPLATES.map((tpl) => (
              <ToggleGroupItem
                key={tpl}
                value={tpl}
                className="px-4 data-[state=on]:border-success data-[state=on]:bg-success data-[state=on]:font-semibold data-[state=on]:text-success-foreground data-[state=on]:hover:bg-success/90 data-[state=on]:hover:text-success-foreground"
              >
                {t(`print.template.${tpl}`)}
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
          <p className="text-muted-foreground text-sm">{t(`print.template.${current}Hint`)}</p>
          <p className="text-muted-foreground text-sm">{t("settings.printTemplateHint")}</p>
        </div>
        {setTemplate.error && (
          <p role="alert" className="text-destructive text-sm">
            {errorMessage(t, setTemplate.error)}
          </p>
        )}
      </section>
    </section>
  );
}
