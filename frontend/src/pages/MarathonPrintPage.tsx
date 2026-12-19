import { useParams, useSearchParams } from "react-router";
import { PrintFrame } from "@/components/print/PrintFrame";
import { usePrintT } from "@/components/print/usePrintT";
import { marathonNeedsLandscape } from "@/features/marathons/print/lib";
import { MarathonSheet } from "@/features/marathons/print/MarathonSheet";
import { useMarathon, useMarathonStandings } from "@/features/marathons/queries";
import { useLanguage, usePrintTemplate } from "@/features/settings/queries";
import { pdfFileName } from "@/lib/fileName";
import { isLanguage } from "@/lib/language";

/**
 * The marathon standings printout, outside the app layout, in its own language.
 * Route: /print/marathons/:id?lang=lt|en
 */
export function MarathonPrintPage() {
  const id = Number(useParams().id);
  const [search] = useSearchParams();
  const { data: appLanguage = "lt" } = useLanguage();
  const lang = search.get("lang") ?? "";
  const language = isLanguage(lang) ? lang : appLanguage;
  // The template last chosen in a print dialog.
  const { data: template = "classical" } = usePrintTemplate();
  const p = usePrintT(language, template);
  const marathon = useMarathon(id);
  const standings = useMarathonStandings(id);
  const query = {
    isPending: marathon.isPending || standings.isPending,
    error: marathon.error ?? standings.error,
  };
  const settings = marathon.data?.settings;
  const data = standings.data;
  const landscape = data !== undefined && marathonNeedsLandscape(data.stages.length);
  const savePdf =
    settings && data
      ? async () => {
          const m = await import("@/features/marathons/print/pdf");
          return m.saveAsPdf(
            <m.MarathonPdf settings={settings} standings={data} p={p} />,
            pdfFileName([settings.name, p.t("marathons.print.title")]),
            p.t("print.saveDialogTitle"),
          );
        }
      : undefined;
  return (
    <PrintFrame query={query} p={p} language={language} landscape={landscape} savePdf={savePdf}>
      {settings && data && <MarathonSheet settings={settings} standings={data} p={p} />}
    </PrintFrame>
  );
}
