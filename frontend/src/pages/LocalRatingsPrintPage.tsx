import { useSearchParams } from "react-router";
import { PrintFrame } from "@/components/print/PrintFrame";
import { usePrintT } from "@/components/print/usePrintT";
import { LocalRatingsSheet } from "@/features/local-ratings/print/LocalRatingsSheet";
import { parseLocalPrintOptions } from "@/features/local-ratings/print/lib";
import { useLocalRatings, useLocalStartRating } from "@/features/local-ratings/queries";
import { useLanguage, usePrintTemplate } from "@/features/settings/queries";
import { pdfFileName } from "@/lib/fileName";
import { today } from "@/lib/today";

/**
 * The local rating list printout, in its own language.
 * Route: /print/local-ratings?lang=lt|en&tc=standard|rapid|blitz&history=1
 */
export function LocalRatingsPrintPage() {
  const [search] = useSearchParams();
  const { data: appLanguage = "lt" } = useLanguage();
  const options = parseLocalPrintOptions(search, appLanguage);
  // The template last chosen in a print dialog.
  const { data: template = "classical" } = usePrintTemplate();
  const p = usePrintT(options.language, template);
  const ratings = useLocalRatings();
  const start = useLocalStartRating();
  const query = {
    isPending: ratings.isPending || start.isPending,
    error: ratings.error ?? start.error,
  };
  const lines = ratings.data?.[options.timeControl];
  const clubStart = start.data;
  const date = today();
  const title = p.t("localRatings.print.title", {
    timeControl: p.t(`tournaments.timeControl.${options.timeControl}`),
  });
  const savePdf =
    lines && clubStart !== undefined
      ? async () => {
          const m = await import("@/features/local-ratings/print/pdf");
          return m.saveAsPdf(
            <m.LocalRatingsPdf
              lines={lines}
              timeControl={options.timeControl}
              history={options.history}
              date={date}
              clubStart={clubStart}
              p={p}
            />,
            pdfFileName([title, date]),
            p.t("print.saveDialogTitle"),
          );
        }
      : undefined;
  return (
    <PrintFrame query={query} p={p} language={options.language} savePdf={savePdf}>
      {lines && clubStart !== undefined && (
        <LocalRatingsSheet
          lines={lines}
          timeControl={options.timeControl}
          history={options.history}
          date={date}
          clubStart={clubStart}
          p={p}
        />
      )}
    </PrintFrame>
  );
}
