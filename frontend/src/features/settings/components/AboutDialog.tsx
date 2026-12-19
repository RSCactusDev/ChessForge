import { openUrl } from "@tauri-apps/plugin-opener";
import { Check, Copy, ExternalLink, Info } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import appIcon from "@/assets/app-icon.png";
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
  const [openFailed, setOpenFailed] = useState(false);
  const label = t("about.open");

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(SOURCE_URL);
      setCopied(true);
    } catch {
      setCopied(false);
    }
  };

  const open = async () => {
    try {
      await openUrl(SOURCE_URL);
      setOpenFailed(false);
    } catch {
      // Offline or no browser: the address can still be copied.
      setOpenFailed(true);
    }
  };

  return (
    <Dialog
      onOpenChange={() => {
        setCopied(false);
        setOpenFailed(false);
      }}
    >
      <DialogTrigger asChild>
        <Button variant="outline" size="icon-sm" aria-label={label} title={label}>
          <Info />
        </Button>
      </DialogTrigger>
      <DialogContent>
        <DialogHeader className="flex-row items-center gap-4 text-left">
          {/* A copy of apps/desktop/icons/128x128@2x.png, the app icon. */}
          <img src={appIcon} alt="" width={72} height={72} className="shrink-0" />
          <div className="grid gap-1.5">
            <DialogTitle>
              {t("app.name")}{" "}
              <span className="font-normal text-muted-foreground">v{APP_VERSION}</span>
            </DialogTitle>
            <DialogDescription>{t("about.description")}</DialogDescription>
          </div>
        </DialogHeader>
        <div className="grid gap-1.5">
          <span className="font-medium text-sm">{t("about.source")}</span>
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={open}
              title={t("about.openInBrowser")}
              className="flex flex-1 items-center gap-1.5 break-all rounded-md border px-2 py-1.5 text-left text-sm underline-offset-4 hover:underline"
            >
              <ExternalLink className="size-4 shrink-0" />
              {SOURCE_URL}
            </button>
            <Button variant="outline" size="sm" onClick={copy}>
              {copied ? <Check /> : <Copy />}
              {copied ? t("about.copied") : t("about.copy")}
            </Button>
          </div>
          {openFailed && (
            <p role="alert" className="text-destructive text-sm">
              {t("about.openFailed")}
            </p>
          )}
        </div>
      </DialogContent>
    </Dialog>
  );
}
