import { ArrowLeft, Printer } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useNavigate, useParams, useSearchParams } from "react-router";
import { Button } from "@/components/ui/button";
import { useLanguage } from "@/features/settings/queries";
import { CrosstableSheet } from "@/features/tournaments/print/CrosstableSheet";
import {
  crosstableNeedsLandscape,
  PRINT_KINDS,
  type PrintKind,
  type PrintOptions,
  parsePrintOptions,
} from "@/features/tournaments/print/lib";
import { PairingsSheet } from "@/features/tournaments/print/PairingsSheet";
import { SlipsSheet } from "@/features/tournaments/print/SlipsSheet";
import { StandingsSheet } from "@/features/tournaments/print/StandingsSheet";
import { type PrintT, usePrintT } from "@/features/tournaments/print/usePrintT";
import {
  usePrintCrosstable,
  usePrintPairings,
  usePrintSlips,
  usePrintStandings,
} from "@/features/tournaments/queries";
import { errorMessage } from "@/lib/errors";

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
  return (
    <Frame query={q} p={p} language={options.language}>
      {q.data && <PairingsSheet sheet={q.data} withResults={options.results} p={p} />}
    </Frame>
  );
}

function Slips({ id, options, p }: Props) {
  const q = usePrintSlips(id, options.round ?? 1);
  return (
    <Frame query={q} p={p} language={options.language}>
      {q.data && <SlipsSheet sheet={q.data} p={p} />}
    </Frame>
  );
}

function Standings({ id, options, p }: Props) {
  const q = usePrintStandings(id, options.round);
  return (
    <Frame query={q} p={p} language={options.language}>
      {q.data && <StandingsSheet sheet={q.data} withRatingChange={options.ratingChange} p={p} />}
    </Frame>
  );
}

function Crosstable({ id, options, p }: Props) {
  const q = usePrintCrosstable(id, options.round);
  const landscape =
    q.data !== undefined && crosstableNeedsLandscape(q.data.lines.length, q.data.gamesPerPair);
  return (
    <Frame query={q} p={p} language={options.language} landscape={landscape}>
      {q.data && <CrosstableSheet sheet={q.data} p={p} />}
    </Frame>
  );
}

type FrameProps = {
  query: { isPending: boolean; error: unknown };
  p: PrintT;
  language: string;
  landscape?: boolean;
  children: ReactNode;
};

/** Toolbar (not printed) and the white sheet. App chrome stays in the app's language. */
function Frame({ query, p, language, landscape = false, children }: FrameProps) {
  const { t } = useTranslation();
  const navigate = useNavigate();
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
        {landscape && <p className="text-neutral-600 text-sm">{t("print.landscapeHint")}</p>}
      </div>
      <main lang={language} className="print-sheet mx-auto max-w-[277mm] px-6 py-6 print:p-0">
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
