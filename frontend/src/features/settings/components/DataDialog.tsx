import { useMutation, useQuery } from "@tanstack/react-query";
import { open, save } from "@tauri-apps/plugin-dialog";
import { Database, Download, Upload } from "lucide-react";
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
import { commands, type DataSummary_Serialize as DataSummary } from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { today } from "@/lib/today";

const EXTENSION = "duelio";
/** Also exports made when the app was called ChessForge. */
const IMPORT_EXTENSIONS = [EXTENSION, "chessforge"];

/**
 * Header button opening "Data": export all data to one file, or import such a
 * file from another computer (it replaces everything here, after a safety copy).
 */
export function DataDialog() {
  const { t } = useTranslation();
  const [isOpen, setIsOpen] = useState(false);
  const [includeFide, setIncludeFide] = useState(true);
  const [incoming, setIncoming] = useState<DataSummary | null>(null);
  const label = t("data.open");

  const summary = useQuery({
    queryKey: ["data", "summary"],
    queryFn: () => commands.dataSummary(),
    enabled: isOpen,
  });
  const exporting = useMutation({
    mutationFn: ({ path, fide }: { path: string; fide: boolean }) =>
      commands.exportData(path, fide),
  });
  const preparing = useMutation({ mutationFn: (path: string) => commands.prepareImport(path) });
  const applying = useMutation({
    mutationFn: () => commands.applyImport(),
    // The whole database changed: start the page afresh (language, theme, data).
    onSuccess: () => window.location.reload(),
  });

  const reset = () => {
    exporting.reset();
    preparing.reset();
    applying.reset();
    setIncoming(null);
  };
  const cancelIncoming = () => {
    if (incoming) void commands.cancelImport();
    setIncoming(null);
  };

  async function onExport() {
    reset();
    const path = await save({
      title: t("data.export.dialogTitle"),
      defaultPath: `Duelio-${today()}.${EXTENSION}`,
      filters: [{ name: "Duelio", extensions: [EXTENSION] }],
    });
    if (path !== null) exporting.mutate({ path, fide: includeFide });
  }

  async function onImport() {
    reset();
    const path = await open({
      title: t("data.import.dialogTitle"),
      multiple: false,
      directory: false,
      filters: [{ name: "Duelio", extensions: IMPORT_EXTENSIONS }],
    });
    if (typeof path !== "string") return;
    try {
      setIncoming(await preparing.mutateAsync(path));
    } catch {
      // Shown below.
    }
  }

  const describe = (s: DataSummary) =>
    [
      t("data.counts.tournaments", { count: s.tournaments }),
      t("data.counts.marathons", { count: s.marathons }),
      t("data.counts.players", { count: s.players }),
      s.fidePlayers > 0
        ? t("data.counts.fideList", { count: s.fidePlayers })
        : t("data.counts.noFideList"),
    ].join(" · ");

  const error = exporting.error ?? preparing.error ?? applying.error;

  return (
    <Dialog
      open={isOpen}
      onOpenChange={(next) => {
        if (!next) cancelIncoming();
        reset();
        setIsOpen(next);
      }}
    >
      <DialogTrigger asChild>
        <Button variant="outline" size="icon-sm" aria-label={label} title={label}>
          <Database />
        </Button>
      </DialogTrigger>
      <DialogContent className="sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>{t("data.title")}</DialogTitle>
          <DialogDescription>{t("data.description")}</DialogDescription>
        </DialogHeader>

        {summary.data && (
          <p className="text-sm">
            <span className="text-muted-foreground">{t("data.here")}</span> {describe(summary.data)}
          </p>
        )}

        <section className="grid gap-2 border-t pt-3">
          <h3 className="font-medium text-sm">{t("data.export.title")}</h3>
          {summary.data && summary.data.fidePlayers > 0 && (
            <label className="flex cursor-pointer items-center gap-2 text-sm">
              <input
                type="checkbox"
                className="size-4 accent-primary"
                checked={includeFide}
                onChange={(e) => setIncludeFide(e.target.checked)}
              />
              {t("data.export.includeFide")}
            </label>
          )}
          <Button
            variant="outline"
            className="w-fit"
            onClick={onExport}
            disabled={exporting.isPending}
          >
            <Download />
            {exporting.isPending ? t("data.export.saving") : t("data.export.button")}
          </Button>
          {exporting.isSuccess && (
            <p role="status" className="text-sm text-success">
              {t("data.export.done", { what: describe(exporting.data) })}
            </p>
          )}
        </section>

        <section className="grid gap-2 border-t pt-3">
          <h3 className="font-medium text-sm">{t("data.import.title")}</h3>
          <p className="text-muted-foreground text-sm">{t("data.import.description")}</p>
          {incoming === null ? (
            <Button
              variant="outline"
              className="w-fit"
              onClick={onImport}
              disabled={preparing.isPending}
            >
              <Upload />
              {preparing.isPending ? t("data.import.reading") : t("data.import.button")}
            </Button>
          ) : (
            <div className="grid gap-2 rounded-md border border-destructive/50 p-3 text-sm">
              <p>
                <span className="text-muted-foreground">{t("data.import.inFile")}</span>{" "}
                {describe(incoming)}
              </p>
              <p className="font-medium">{t("data.import.confirm")}</p>
              <p className="text-muted-foreground">{t("data.import.safety")}</p>
              <div className="flex gap-2">
                <Button
                  variant="destructive"
                  disabled={applying.isPending}
                  onClick={() => applying.mutate()}
                >
                  {t("data.import.yes")}
                </Button>
                <Button variant="outline" onClick={cancelIncoming}>
                  {t("syncNames.no")}
                </Button>
              </div>
            </div>
          )}
        </section>

        {error && (
          <p role="alert" className="text-destructive text-sm">
            {errorMessage(t, error)}
          </p>
        )}
      </DialogContent>
    </Dialog>
  );
}
