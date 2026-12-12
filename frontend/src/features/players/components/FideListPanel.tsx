import { open } from "@tauri-apps/plugin-dialog";
import { Download, RefreshCw } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { errorMessage } from "@/lib/errors";
import { useFideListInfo, useImportFideList } from "../queries";
import { RatingUpdatesDialog } from "./RatingUpdatesDialog";

/** Where FIDE publishes the monthly list (shown as text: the app opens only GitHub). */
const FIDE_DOWNLOAD = "ratings.fide.com/download";

/**
 * The imported FIDE rating list: its date and size, and a button to import a
 * newer one (the zip from ratings.fide.com, or the TXT inside it).
 */
export function FideListPanel({ locale }: { locale: string }) {
  const { t } = useTranslation();
  const info = useFideListInfo();
  const [progress, setProgress] = useState(0);
  const importList = useImportFideList(setProgress);
  const [updating, setUpdating] = useState(false);

  async function onImport() {
    importList.reset();
    const path = await open({
      title: t("players.fide.chooseFile"),
      multiple: false,
      directory: false,
      filters: [{ name: t("players.fide.fileType"), extensions: ["zip", "txt"] }],
    });
    if (typeof path === "string") {
      setProgress(0);
      importList.mutate(path);
    }
  }

  const list = info.data;
  return (
    <div className="grid gap-2 rounded-md border p-3 text-sm">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <p>
          <span className="font-medium">{t("players.fide.title")}: </span>
          {list
            ? t("players.fide.status", {
                count: list.players,
                players: new Intl.NumberFormat(locale).format(list.players),
                date: new Intl.DateTimeFormat(locale, { dateStyle: "long" }).format(
                  new Date(list.importedAt),
                ),
                file: list.fileName,
              })
            : t("players.fide.none", { site: FIDE_DOWNLOAD })}
        </p>
        <div className="flex flex-wrap gap-2">
          {list && (
            <Button
              variant="outline"
              size="sm"
              onClick={() => setUpdating(true)}
              disabled={importList.isPending}
            >
              <RefreshCw />
              {t("players.ratingUpdates.open")}
            </Button>
          )}
          <Button variant="outline" size="sm" onClick={onImport} disabled={importList.isPending}>
            <Download />
            {list ? t("players.fide.update") : t("players.fide.import")}
          </Button>
        </div>
      </div>
      <RatingUpdatesDialog open={updating} onOpenChange={setUpdating} />
      {importList.isPending && (
        <div className="grid gap-1">
          <progress className="h-2 w-full accent-primary" max={1} value={progress} />
          <p className="text-muted-foreground text-xs">
            {t("players.fide.importing", { percent: Math.round(progress * 100) })}
          </p>
        </div>
      )}
      {importList.isError && (
        <p role="alert" className="text-destructive">
          {errorMessage(t, importList.error)}
        </p>
      )}
      {importList.isSuccess && importList.data.skipped > 0 && (
        <p className="text-muted-foreground text-xs">
          {t("players.fide.skipped", { count: importList.data.skipped })}
        </p>
      )}
    </div>
  );
}
