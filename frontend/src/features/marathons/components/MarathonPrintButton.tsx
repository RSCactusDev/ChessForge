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
import type { Language, MarathonId } from "@/lib/bindings";
import { LANGUAGES } from "@/lib/language";
import { marathonPrintPath } from "../print/lib";

/** "Print…": choose the printout's language, then open the print view (print or PDF). */
export function MarathonPrintButton({ marathon }: { marathon: MarathonId }) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { data: appLanguage = "lt" } = useLanguage();
  const [open, setOpen] = useState(false);
  const [language, setLanguage] = useState<Language>(appLanguage);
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
              navigate(marathonPrintPath(marathon, language));
            }}
          >
            <DialogHeader>
              <DialogTitle>{t("marathons.print.dialogTitle")}</DialogTitle>
              <DialogDescription>{t("print.dialogDescription")}</DialogDescription>
            </DialogHeader>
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
