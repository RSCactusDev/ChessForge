import { ArrowLeft, FileDown, Printer } from "lucide-react";
import { type ReactNode, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useNavigate } from "react-router";
import { Button } from "@/components/ui/button";
import { errorMessage } from "@/lib/errors";
import { loadCharmingFont } from "./htmlFonts";
import type { PrintT } from "./usePrintT";

export type PrintFrameProps = {
  query: { isPending: boolean; error: unknown };
  p: PrintT;
  language: string;
  landscape?: boolean;
  /** A note shown in the toolbar (not printed). */
  hint?: string;
  /** Saves the printout as a PDF; resolves to the path, or null if cancelled. */
  savePdf?: () => Promise<string | null>;
  children: ReactNode;
};

/** Toolbar (not printed) and the white sheet. App chrome stays in the app's language. */
export function PrintFrame({
  query,
  p,
  language,
  landscape = false,
  hint,
  savePdf,
  children,
}: PrintFrameProps) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const [saving, setSaving] = useState(false);
  const [saved, setSaved] = useState<string | null>(null);
  const [saveError, setSaveError] = useState<unknown>(null);
  const template = p.template ?? "classical";
  useEffect(() => {
    if (template === "charming") loadCharmingFont();
  }, [template]);
  const onSave = async () => {
    if (!savePdf) return;
    setSaving(true);
    setSaved(null);
    setSaveError(null);
    try {
      const path = await savePdf();
      if (path) setSaved(path.split(/[\\/]/).pop() ?? path);
    } catch (error) {
      setSaveError(error);
    } finally {
      setSaving(false);
    }
  };
  return (
    <div className="min-h-screen bg-white text-black">
      {landscape && <style>{"@page { size: A4 landscape; }"}</style>}
      <div className="no-print sticky top-0 flex flex-wrap items-center gap-3 border-b bg-neutral-100 px-6 py-3">
        <Button variant="outline" size="sm" onClick={() => navigate(-1)} className="text-black">
          <ArrowLeft />
          {t("print.back")}
        </Button>
        <Button size="sm" onClick={() => window.print()} disabled={query.isPending}>
          <Printer />
          {t("print.print")}
        </Button>
        <Button
          size="sm"
          variant="outline"
          className="text-black"
          onClick={() => void onSave()}
          disabled={!savePdf || saving}
        >
          <FileDown />
          {saving ? t("print.saving") : t("print.savePdf")}
        </Button>
        {saved && (
          <p className="text-green-700 text-sm" role="status">
            {t("print.saved", { file: saved })}
          </p>
        )}
        {saveError != null && (
          <p role="alert" className="text-red-700 text-sm">
            {errorMessage(t, saveError)}
          </p>
        )}
        {landscape && <p className="text-neutral-600 text-sm">{t("print.landscapeHint")}</p>}
        {hint && <p className="text-neutral-600 text-sm">{hint}</p>}
      </div>
      <main
        lang={language}
        data-template={template}
        className="print-sheet mx-auto max-w-[277mm] px-6 py-6 print:p-0"
      >
        {query.isPending && !query.error && <p>{t("app.loading")}</p>}
        {query.error != null && (
          <p role="alert" className="text-red-700">
            {errorMessage(p.t, query.error)}
          </p>
        )}
        {children}
      </main>
    </div>
  );
}
