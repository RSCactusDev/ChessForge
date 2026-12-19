import { useParams, useSearchParams } from "react-router";
import { PrintFrame as Frame } from "@/components/print/PrintFrame";
import { type PrintT, usePrintT } from "@/components/print/usePrintT";
import { localStandings } from "@/features/local-ratings/lib";
import { useLocalRatingReports } from "@/features/local-ratings/queries";
import { useLanguage } from "@/features/settings/queries";
import { CrosstableSheet } from "@/features/tournaments/print/CrosstableSheet";
import {
  PRINT_KINDS,
  type PrintKind,
  type PrintOptions,
  parsePrintOptions,
  sheetNeedsLandscape,
} from "@/features/tournaments/print/lib";
import { PairingsSheet } from "@/features/tournaments/print/PairingsSheet";
import { SlipsSheet } from "@/features/tournaments/print/SlipsSheet";
import { afterRoundTitle, StandingsSheet } from "@/features/tournaments/print/StandingsSheet";
import {
  usePrintCrosstable,
  usePrintPairings,
  usePrintSlips,
  usePrintStandings,
} from "@/features/tournaments/queries";
import { orderCrosstable } from "@/lib/crosstableOrder";
import { pdfFileName } from "@/lib/fileName";

/**
 * A printout, outside the app layout: black on white, A4, in its own language.
 * Route: /print/tournaments/:id/:kind?lang=lt|en&round=n&results=1&rating=1
 */
export function PrintPage() {
  const params = useParams();
  const [search] = useSearchParams();
  const { data: appLanguage = "lt" } = useLanguage();
  const id = Number(params.id);
  const kind = PRINT_KINDS.find((k) => k === params.kind) ?? "pairings";
  const options = parsePrintOptions(search, appLanguage);
  const p = usePrintT(options.language);
  return <PrintView id={id} kind={kind} options={options} p={p} />;
}

type ViewProps = { id: number; kind: PrintKind; options: PrintOptions; p: PrintT };

function PrintView({ id, kind, options, p }: ViewProps) {
  switch (kind) {
    case "pairings":
      return <Pairings id={id} options={options} p={p} />;
    case "slips":
      return <Slips id={id} options={options} p={p} />;
    case "standings":
      return <Standings id={id} options={options} p={p} />;
    case "crosstable":
      return <Crosstable id={id} options={options} p={p} />;
  }
}

type Props = Omit<ViewProps, "kind">;

function Pairings({ id, options, p }: Props) {
  const q = usePrintPairings(id, options.round ?? 1);
  const pdf = q.data
    ? async () => {
        const m = await import("@/features/tournaments/print/pdf");
        const sheet = q.data;
        return m.saveAsPdf(
          <m.PairingsPdf sheet={sheet} withResults={options.results} p={p} />,
          pdfFileName([
            sheet.header.name,
            p.t("print.kinds.pairings"),
            p.t("print.round", { number: sheet.round }),
          ]),
          p.t("print.saveDialogTitle"),
        );
      }
    : undefined;
  return (
    <Frame query={q} p={p} language={options.language} savePdf={pdf}>
      {q.data && <PairingsSheet sheet={q.data} withResults={options.results} p={p} />}
    </Frame>
  );
}

function Slips({ id, options, p }: Props) {
  const q = usePrintSlips(id, options.round ?? 1);
  const pdf = q.data
    ? async () => {
        const m = await import("@/features/tournaments/print/pdf");
        const sheet = q.data;
        return m.saveAsPdf(
          <m.SlipsPdf sheet={sheet} p={p} />,
          pdfFileName([
            sheet.header.name,
            p.t("print.kinds.slips"),
            p.t("print.round", { number: sheet.round }),
          ]),
          p.t("print.saveDialogTitle"),
        );
      }
    : undefined;
  return (
    <Frame query={q} p={p} language={options.language} savePdf={pdf}>
      {q.data && <SlipsSheet sheet={q.data} p={p} />}
    </Frame>
  );
}

function Standings({ id, options, p }: Props) {
  const sheetQuery = usePrintStandings(id, options.round);
  const local = useLocalRatingReports(id, options.localRating);
  const localRatings = options.localRating && local.data ? localStandings(local.data) : undefined;
  const q = {
    isPending: sheetQuery.isPending || (options.localRating && local.isPending),
    error: sheetQuery.error ?? local.error,
    data: options.localRating && !local.data ? undefined : sheetQuery.data,
  };
  const ready = q.data;
  const pdf = ready
    ? async () => {
        const m = await import("@/features/tournaments/print/pdf");
        const sheet = ready;
        return m.saveAsPdf(
          <m.StandingsPdf
            sheet={sheet}
            withRatingChange={options.ratingChange}
            localRatings={localRatings}
            p={p}
          />,
          pdfFileName([
            sheet.header.name,
            afterRoundTitle("standings", sheet.afterRound, sheet.roundCount, p),
          ]),
          p.t("print.saveDialogTitle"),
        );
      }
    : undefined;
  return (
    <Frame query={q} p={p} language={options.language} savePdf={pdf}>
      {q.data && (
        <StandingsSheet
          sheet={q.data}
          withRatingChange={options.ratingChange}
          localRatings={localRatings}
          p={p}
        />
      )}
    </Frame>
  );
}

function Crosstable({ id, options, p }: Props) {
  const q = usePrintCrosstable(id, options.round);
  const landscape = q.data !== undefined && sheetNeedsLandscape(q.data);
  const ordered = q.data
    ? orderCrosstable(
        q.data.lines,
        (l) => l.player.startNumber,
        options.byStartNumber ? "startNumber" : "place",
      )
    : undefined;
  const sheet = q.data && ordered ? { ...q.data, lines: ordered.rows } : undefined;
  const labels = ordered?.labels;
  const pdf = sheet
    ? async () => {
        const m = await import("@/features/tournaments/print/pdf");
        return m.saveAsPdf(
          <m.CrosstablePdf sheet={sheet} labels={labels} p={p} />,
          pdfFileName([
            sheet.header.name,
            afterRoundTitle("crosstable", sheet.afterRound, sheet.roundCount, p),
          ]),
          p.t("print.saveDialogTitle"),
        );
      }
    : undefined;
  return (
    <Frame query={q} p={p} language={options.language} landscape={landscape} savePdf={pdf}>
      {sheet && <CrosstableSheet sheet={sheet} labels={labels} p={p} />}
    </Frame>
  );
}
