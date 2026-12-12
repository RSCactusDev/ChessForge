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
import type { Language, TimeControl } from "@/lib/bindings";
import { LANGUAGES } from "@/lib/language";
import { localPrintPath } from "../print/lib";

/** "Print…": the list in the shown time control, optionally with each player's history. */
export function LocalPrintButton({ timeControl }: { timeControl: TimeControl }) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { data: appLanguage = "lt" } = useLanguage();
  const [open, setOpen] = useState(false);
  const [language, setLanguage] = useState<Language>(appLanguage);
  const [history, setHistory] = useState(false);
  return (
    <>
      <Button
        variant="outline"
        onClick={() => {
          setLanguage(appLanguage);
          setOpen(true);
        }}
      >
        <Printer />
        {t("print.button")}
      </Button>
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogContent className="sm:max-w-md">
          <form
            className="grid gap-4"
            onSubmit={(e) => {
              e.preventDefault();
              navigate(localPrintPath({ language, timeControl, history }));
            }}
          >
            <DialogHeader>
              <DialogTitle>{t("localRatings.print.dialogTitle")}</DialogTitle>
              <DialogDescription>{t("print.dialogDescription")}</DialogDescription>
            </DialogHeader>
            <label className="flex cursor-pointer items-center gap-2 text-sm">
              <input
                type="checkbox"
                className="size-4 accent-primary"
                checked={history}
                onChange={(e) => setHistory(e.target.checked)}
              />
              {t("localRatings.print.withHistory")}
            </label>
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
        </DialogContent>
      </Dialog>
    </>
  );
}
