import { Printer } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useNavigate } from "react-router";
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
import { useLanguage } from "@/features/settings/queries";
import type { Language, TournamentId } from "@/lib/bindings";
import { LANGUAGES } from "@/lib/language";
import { type PrintKind, type PrintOptions, printPath } from "./lib";

type Props = {
  tournament: TournamentId;
  /** The printouts offered here, the first preselected. */
  kinds: readonly PrintKind[];
  defaults: Omit<PrintOptions, "language">;
  /** Offer the local rating columns (final standings of a tournament rated locally). */
  localAvailable?: boolean;
};

/** "Print…" button: choose the printout and its language, then open the print view. */
export function PrintButton({ tournament, kinds, defaults, localAvailable }: Props) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  return (
    <>
      <Button variant="outline" size="sm" onClick={() => setOpen(true)}>
        <Printer />
        {t("print.button")}
      </Button>
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogContent className="sm:max-w-md">
          {open && (
            <PrintForm
              tournament={tournament}
              kinds={kinds}
              defaults={defaults}
              localAvailable={localAvailable}
            />
          )}
        </DialogContent>
      </Dialog>
    </>
  );
}

function PrintForm({ tournament, kinds, defaults, localAvailable }: Props) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { data: appLanguage = "lt" } = useLanguage();
  const [kind, setKind] = useState<PrintKind>(kinds[0] ?? "pairings");
  const [language, setLanguage] = useState<Language>(appLanguage);
  const [results, setResults] = useState(defaults.results);
  const [ratingChange, setRatingChange] = useState(defaults.ratingChange);
  const [localRating, setLocalRating] = useState(defaults.localRating && !!localAvailable);
  const [byStartNumber, setByStartNumber] = useState(defaults.byStartNumber);

  return (
    <form
      className="grid gap-4"
      onSubmit={(e) => {
        e.preventDefault();
        navigate(
          printPath(tournament, kind, {
            ...defaults,
            language,
            results,
            ratingChange,
            localRating: localRating && !!localAvailable,
            byStartNumber,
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
      {kind === "standings" && (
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
      {kind === "standings" && localAvailable && (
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
      {kind === "crosstable" && (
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
        <Button type="submit">
          <Printer />
          {t("print.open")}
        </Button>
      </DialogFooter>
    </form>
  );
}
