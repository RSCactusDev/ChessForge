import { save } from "@tauri-apps/plugin-dialog";
import { FileOutput } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { safeFileName } from "@/features/tournaments/print/lib";
import { useExportTrf } from "@/features/tournaments/queries";
import type { TournamentId } from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";

/** The last part of a path, for "Saved: …". */
export function baseName(path: string): string {
  return path.split(/[/\\]/).pop() ?? path;
}

/**
 * Saves the tournament as a FIDE TRF file: asks where, then the app writes it.
 * Only closed rounds are included.
 */
export function ExportTrfButton({ id, name }: { id: TournamentId; name: string }) {
  const { t } = useTranslation();
  const exportTrf = useExportTrf();

  async function onClick() {
    exportTrf.reset();
    const path = await save({
      title: t("tournaments.page.exportTrfDialogTitle"),
      defaultPath: safeFileName([name], "trf"),
      filters: [{ name: "TRF", extensions: ["trf", "txt"] }],
    });
    if (path !== null) exportTrf.mutate({ id, path });
  }

  return (
    <div className="grid justify-items-end gap-1">
      <Button variant="outline" onClick={onClick} disabled={exportTrf.isPending}>
        <FileOutput />
        {exportTrf.isPending
          ? t("tournaments.page.exportTrfSaving")
          : t("tournaments.page.exportTrf")}
      </Button>
      {exportTrf.isSuccess && (
        <p role="status" className="text-muted-foreground text-xs">
          {t("tournaments.page.exportTrfSaved", { file: baseName(exportTrf.variables.path) })}
        </p>
      )}
      {exportTrf.isError && (
        <p role="alert" className="text-destructive text-xs">
          {errorMessage(t, exportTrf.error)}
        </p>
      )}
    </div>
  );
}
