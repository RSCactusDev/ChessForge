import { FileStack, Printer } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useNavigate } from "react-router";
import { PRINT_TEMPLATES } from "@/components/print/template";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { useLanguage, usePrintTemplate, useSetPrintTemplate } from "@/features/settings/queries";
import type { Language, PrintTemplate, TournamentId } from "@/lib/bindings";
import { LANGUAGES } from "@/lib/language";
import { type Category, categoryLabel } from "../category";
import { type PrintKind, type PrintOptions, printPath, REPORT_PARTS, type ReportPart } from "./lib";

type Props = {
  tournament: TournamentId;
  /** The printouts offered here, the first preselected. */
  kinds: readonly PrintKind[];
  defaults: Omit<PrintOptions, "language" | "parts" | "template" | "category">;
  /** The filter shown on the standings page: offered for the standings printout. */
  category?: Category | null;
  /** Offer the local rating columns (final standings of a tournament rated locally). */
  localAvailable?: boolean;
  /** Show the button as "Report…" (for a dialog that starts on the report). */
  asReport?: boolean;
};

/** "Print…" button: choose the printout and its language, then open the print view. */
export function PrintButton({
  tournament,
  kinds,
  defaults,
  category,
  localAvailable,
  asReport,
}: Props) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  return (
    <>
      <Button
        variant="outline"
        // Next to the tournament page's other buttons, the report button is full size.
        size={asReport ? "default" : "sm"}
        onClick={() => setOpen(true)}
      >
        {asReport ? <FileStack /> : <Printer />}
        {asReport ? t("print.reportButton") : t("print.button")}
      </Button>
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogContent className="sm:max-w-md">
          {open && (
            <PrintForm
              tournament={tournament}
              kinds={kinds}
              defaults={defaults}
              category={category}
              localAvailable={localAvailable}
            />
          )}
        </DialogContent>
      </Dialog>
    </>
  );
}

function PrintForm({ tournament, kinds, defaults, category, localAvailable }: Props) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { data: appLanguage = "lt" } = useLanguage();
  const [kind, setKind] = useState<PrintKind>(kinds[0] ?? "pairings");
  const [language, setLanguage] = useState<Language>(appLanguage);
  const { data: savedTemplate = "classical" } = usePrintTemplate();
  const [chosenTemplate, setTemplate] = useState<PrintTemplate | null>(null);
  const template = chosenTemplate ?? savedTemplate;
  const saveTemplate = useSetPrintTemplate();
  const [results, setResults] = useState(defaults.results);
  const [ratingChange, setRatingChange] = useState(defaults.ratingChange);
  const [localRating, setLocalRating] = useState(defaults.localRating && !!localAvailable);
  const [byStartNumber, setByStartNumber] = useState(defaults.byStartNumber);
  const [onlyCategory, setOnlyCategory] = useState(true);
  const [parts, setParts] = useState<readonly ReportPart[]>(REPORT_PARTS);
  const report = kind === "report";
  const showsStandings = kind === "standings" || (report && parts.includes("standings"));
  const showsCrosstable = kind === "crosstable" || (report && parts.includes("crosstable"));
  const togglePart = (part: ReportPart, on: boolean) =>
    setParts(REPORT_PARTS.filter((p) => (p === part ? on : parts.includes(p))));

  return (
    <form
      className="grid gap-4"
      onSubmit={(e) => {
        e.preventDefault();
        // Remembered for the next printout.
        if (template !== savedTemplate) saveTemplate.mutate(template);
        navigate(
          printPath(tournament, kind, {
            ...defaults,
            language,
            template,
            results,
            ratingChange,
            localRating: localRating && !!localAvailable,
            byStartNumber,
            category: onlyCategory && category ? category : null,
            parts,
          }),
        );
      }}
    >
      <DialogHeader>
        <DialogTitle>{t("print.dialogTitle")}</DialogTitle>
        <DialogDescription>{t("print.dialogDescription")}</DialogDescription>
      </DialogHeader>
      <fieldset className="grid gap-2">
        <legend className="mb-1 font-medium text-sm">{t("print.what")}</legend>
        {kinds.map((k) => (
          <label key={k} className="flex cursor-pointer items-center gap-2 text-sm">
            <input
              type="radio"
              name="print-kind"
              className="size-4 accent-primary"
              checked={kind === k}
              onChange={() => setKind(k)}
            />
            {t(`print.kinds.${k}`)}
          </label>
        ))}
      </fieldset>
      {kind === "pairings" && (
        <label className="flex cursor-pointer items-center gap-2 text-sm">
          <input
            type="checkbox"
            className="size-4 accent-primary"
            checked={results}
            onChange={(e) => setResults(e.target.checked)}
          />
          {t("print.withResults")}
        </label>
      )}
      {report && (
        <fieldset className="grid gap-2 border-l-2 pl-3">
          <legend className="mb-1 text-muted-foreground text-sm">{t("print.reportParts")}</legend>
          {REPORT_PARTS.map((part) => (
            <label key={part} className="flex cursor-pointer items-center gap-2 text-sm">
              <input
                type="checkbox"
                className="size-4 accent-primary"
                checked={parts.includes(part)}
                onChange={(e) => togglePart(part, e.target.checked)}
              />
              {t(`print.kinds.${part}`)}
            </label>
          ))}
        </fieldset>
      )}
      {kind === "standings" && category && (
        <label className="flex cursor-pointer items-center gap-2 text-sm">
          <input
            type="checkbox"
            className="size-4 accent-primary"
            checked={onlyCategory}
            onChange={(e) => setOnlyCategory(e.target.checked)}
          />
          {t("print.onlyCategory", { category: categoryLabel(t, category) })}
        </label>
      )}
      {showsStandings && (
        <label className="flex cursor-pointer items-center gap-2 text-sm">
          <input
            type="checkbox"
            className="size-4 accent-primary"
            checked={ratingChange}
            onChange={(e) => setRatingChange(e.target.checked)}
          />
          {t("print.withRatingChange")}
        </label>
      )}
      {showsStandings && localAvailable && (
        <label className="flex cursor-pointer items-center gap-2 text-sm">
          <input
            type="checkbox"
            className="size-4 accent-primary"
            checked={localRating}
            onChange={(e) => setLocalRating(e.target.checked)}
          />
          {t("print.withLocalRating")}
        </label>
      )}
      {showsCrosstable && (
        <label className="flex cursor-pointer items-center gap-2 text-sm">
          <input
            type="checkbox"
            className="size-4 accent-primary"
            checked={byStartNumber}
            onChange={(e) => setByStartNumber(e.target.checked)}
          />
          {t("print.byStartNumber")}
        </label>
      )}
      <div className="grid gap-2">
        <span className="font-medium text-sm">{t("print.template.label")}</span>
        <ToggleGroup
          type="single"
          variant="outline"
          aria-label={t("print.template.label")}
          value={template}
          onValueChange={(value) => {
            const found = PRINT_TEMPLATES.find((x) => x === value);
            if (found) setTemplate(found);
          }}
          className="w-fit"
        >
          {PRINT_TEMPLATES.map((x) => (
            <ToggleGroupItem key={x} value={x} className="px-3">
              {t(`print.template.${x}`)}
            </ToggleGroupItem>
          ))}
        </ToggleGroup>
        <p className="text-muted-foreground text-xs">{t(`print.template.${template}Hint`)}</p>
      </div>
      <div className="grid gap-2">
        <span className="font-medium text-sm">{t("print.language")}</span>
        <ToggleGroup
          type="single"
          variant="outline"
          aria-label={t("print.language")}
          value={language}
          onValueChange={(value) => {
            const found = LANGUAGES.find((l) => l === value);
            if (found) setLanguage(found);
          }}
          className="w-fit"
        >
          {LANGUAGES.map((l) => (
            <ToggleGroupItem key={l} value={l} className="px-3">
              {t(`languages.${l}Full`)}
            </ToggleGroupItem>
          ))}
        </ToggleGroup>
      </div>
      <DialogFooter>
        <Button type="submit" disabled={report && parts.length === 0}>
          <Printer />
          {t("print.open")}
        </Button>
      </DialogFooter>
    </form>
  );
}
