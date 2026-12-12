import { Check, Copy, Info } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";
import { APP_VERSION, SOURCE_URL } from "@/lib/about";

/** Header button opening "About": what the app is, its version, and the source link. */
export function AboutDialog() {
  const { t } = useTranslation();
  const [copied, setCopied] = useState(false);
  const label = t("about.open");

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(SOURCE_URL);
      setCopied(true);
    } catch {
      setCopied(false);
    }
  };

  return (
    <Dialog onOpenChange={() => setCopied(false)}>
      <DialogTrigger asChild>
        <Button variant="outline" size="icon-sm" aria-label={label} title={label}>
          <Info />
        </Button>
      </DialogTrigger>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>
            {t("app.name")}{" "}
            <span className="font-normal text-muted-foreground">v{APP_VERSION}</span>
          </DialogTitle>
          <DialogDescription>{t("about.description")}</DialogDescription>
        </DialogHeader>
        <div className="grid gap-1.5">
          <span className="font-medium text-sm">{t("about.source")}</span>
          <div className="flex items-center gap-2">
            <code className="flex-1 select-all break-all rounded-md border px-2 py-1.5 text-sm">
              {SOURCE_URL}
            </code>
            <Button variant="outline" size="sm" onClick={copy}>
              {copied ? <Check /> : <Copy />}
              {copied ? t("about.copied") : t("about.copy")}
            </Button>
          </div>
        </div>
      </DialogContent>
    </Dialog>
  );
}
