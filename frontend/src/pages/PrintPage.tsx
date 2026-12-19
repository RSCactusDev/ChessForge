import type { ReactNode } from "react";
import { useParams, useSearchParams } from "react-router";
import { PrintFrame as Frame } from "@/components/print/PrintFrame";
import { type PrintT, usePrintT } from "@/components/print/usePrintT";
import { localStandings } from "@/features/local-ratings/lib";
import { useLocalRatingReports } from "@/features/local-ratings/queries";
import { useLanguage } from "@/features/settings/queries";
import { ColorsSheet } from "@/features/tournaments/print/ColorsSheet";
import { CrosstableSheet } from "@/features/tournaments/print/CrosstableSheet";
import {
  colorsNeedLandscape,
  PRINT_KINDS,
  type PrintKind,
  type PrintOptions,
  parsePrintOptions,
  sheetNeedsLandscape,
} from "@/features/tournaments/print/lib";
import { AllPairingsSheet, PairingsSheet } from "@/features/tournaments/print/PairingsSheet";
import { PlayerListSheet } from "@/features/tournaments/print/PlayerListSheet";
import { SlipsSheet } from "@/features/tournaments/print/SlipsSheet";
import { afterRoundTitle, StandingsSheet } from "@/features/tournaments/print/StandingsSheet";
import {
  usePrintAllPairings,
  usePrintColors,
  usePrintCrosstable,
  usePrintPairings,
  usePrintPlayerList,
  usePrintSlips,
  usePrintStandings,
} from "@/features/tournaments/queries";
import type { CrosstableSheet_Serialize as CrosstableData } from "@/lib/bindings";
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
  const p = usePrintT(options.language, options.template);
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
    case "playerList":
      return <PlayerList id={id} options={options} p={p} />;
    case "colors":
      return <Colors id={id} options={options} p={p} />;
    case "report":
      return <Report id={id} options={options} p={p} />;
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

/** The crosstable's rows in the chosen order, with their numbers. */
function ordered(data: CrosstableData | undefined, byStartNumber: boolean) {
  if (!data) return { sheet: undefined, labels: undefined };
  const o = orderCrosstable(
    data.lines,
    (l) => l.player.startNumber,
    byStartNumber ? "startNumber" : "place",
  );
  return { sheet: { ...data, lines: o.rows }, labels: o.labels };
}

function Crosstable({ id, options, p }: Props) {
  const q = usePrintCrosstable(id, options.round);
  const landscape = q.data !== undefined && sheetNeedsLandscape(q.data);
  const { sheet, labels } = ordered(q.data, options.byStartNumber);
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

function PlayerList({ id, options, p }: Props) {
  const q = usePrintPlayerList(id);
  const pdf = q.data
    ? async () => {
        const m = await import("@/features/tournaments/print/pdf");
        const sheet = q.data;
        return m.saveAsPdf(
          <m.PlayerListPdf sheet={sheet} p={p} />,
          pdfFileName([sheet.header.name, p.t("print.kinds.playerList")]),
          p.t("print.saveDialogTitle"),
        );
      }
    : undefined;
  return (
    <Frame query={q} p={p} language={options.language} savePdf={pdf}>
      {q.data && <PlayerListSheet sheet={q.data} p={p} />}
    </Frame>
  );
}

function Colors({ id, options, p }: Props) {
  const q = usePrintColors(id);
  const landscape = q.data !== undefined && colorsNeedLandscape(q.data.rounds);
  const pdf = q.data
    ? async () => {
        const m = await import("@/features/tournaments/print/pdf");
        const sheet = q.data;
        return m.saveAsPdf(
          <m.ColorsPdf sheet={sheet} p={p} />,
          pdfFileName([sheet.header.name, p.t("print.kinds.colors")]),
          p.t("print.saveDialogTitle"),
        );
      }
    : undefined;
  return (
    <Frame query={q} p={p} language={options.language} landscape={landscape} savePdf={pdf}>
      {q.data && <ColorsSheet sheet={q.data} p={p} />}
    </Frame>
  );
}

/**
 * Several printouts in one: each part starts on a new page. In the PDF a wide part
 * gets its own landscape page; when printing, it does where the system supports it.
 */
function Report({ id, options, p }: Props) {
  const has = (part: (typeof options.parts)[number]) => options.parts.includes(part);
  const players = usePrintPlayerList(id, has("playerList"));
  const pairingsQ = usePrintAllPairings(id, options.round, has("allPairings"));
  const standingsQ = usePrintStandings(id, options.round, has("standings"));
  const crossQ = usePrintCrosstable(id, options.round, has("crosstable"));
  const colorsQ = usePrintColors(id, has("colors"));
  const withLocal = has("standings") && options.localRating;
  const local = useLocalRatingReports(id, withLocal);
  const localRatings = withLocal && local.data ? localStandings(local.data) : undefined;
  const parts = [
    has("playerList") ? players : null,
    has("allPairings") ? pairingsQ : null,
    has("standings") ? standingsQ : null,
    has("crosstable") ? crossQ : null,
    has("colors") ? colorsQ : null,
    withLocal ? local : null,
  ].filter((q) => q !== null);
  const query = {
    isPending: parts.some((q) => q.isPending),
    error: parts.find((q) => q.error)?.error ?? null,
  };
  const ready = !query.isPending && query.error === null && parts.length > 0;
  const { sheet: cross, labels } = ordered(crossQ.data, options.byStartNumber);
  const name =
    players.data?.header.name ??
    pairingsQ.data?.[0]?.header.name ??
    standingsQ.data?.header.name ??
    crossQ.data?.header.name ??
    colorsQ.data?.header.name ??
    "";
  const wide =
    (has("crosstable") && cross !== undefined && sheetNeedsLandscape(cross)) ||
    (has("colors") && colorsQ.data !== undefined && colorsNeedLandscape(colorsQ.data.rounds));

  const pdf = ready
    ? async () => {
        const m = await import("@/features/tournaments/print/pdf");
        return m.saveAsPdf(
          <m.ReportPdf name={name} p={p}>
            {has("playerList") && players.data && <m.PlayerListPage sheet={players.data} p={p} />}
            {has("allPairings") && pairingsQ.data && pairingsQ.data.length > 0 && (
              <m.AllPairingsPage sheets={pairingsQ.data} p={p} />
            )}
            {has("standings") && standingsQ.data && (
              <m.StandingsPage
                sheet={standingsQ.data}
                withRatingChange={options.ratingChange}
                localRatings={localRatings}
                p={p}
              />
            )}
            {has("crosstable") && cross && <m.CrosstablePage sheet={cross} labels={labels} p={p} />}
            {has("colors") && colorsQ.data && <m.ColorsPage sheet={colorsQ.data} p={p} />}
          </m.ReportPdf>,
          pdfFileName([name, p.t("print.kinds.report")]),
          p.t("print.saveDialogTitle"),
        );
      }
    : undefined;

  const sections: { key: string; node: ReactNode }[] = [];
  if (has("playerList") && players.data) {
    sections.push({ key: "playerList", node: <PlayerListSheet sheet={players.data} p={p} /> });
  }
  if (has("allPairings") && pairingsQ.data && pairingsQ.data.length > 0) {
    sections.push({
      key: "allPairings",
      node: <AllPairingsSheet sheets={pairingsQ.data} p={p} />,
    });
  }
  if (has("standings") && standingsQ.data) {
    sections.push({
      key: "standings",
      node: (
        <StandingsSheet
          sheet={standingsQ.data}
          withRatingChange={options.ratingChange}
          localRatings={localRatings}
          p={p}
        />
      ),
    });
  }
  if (has("crosstable") && cross) {
    sections.push({
      key: "crosstable",
      node: (
        <div className={sheetNeedsLandscape(cross) ? "print-wide" : ""}>
          <CrosstableSheet sheet={cross} labels={labels} p={p} />
        </div>
      ),
    });
  }
  if (has("colors") && colorsQ.data) {
    sections.push({
      key: "colors",
      node: (
        <div className={colorsNeedLandscape(colorsQ.data.rounds) ? "print-wide" : ""}>
          <ColorsSheet sheet={colorsQ.data} p={p} />
        </div>
      ),
    });
  }

  return (
    <Frame
      query={query}
      p={p}
      language={options.language}
      savePdf={pdf}
      hint={wide ? p.t("print.reportWideHint") : undefined}
    >
      {/* Wide parts get a landscape page where the system supports named pages. */}
      <style>{"@page wide { size: A4 landscape; } .print-wide { page: wide; }"}</style>
      {ready &&
        sections.map((section, i) => (
          <section key={section.key} className={i > 0 ? "mt-8 break-before-page print:mt-0" : ""}>
            {section.node}
          </section>
        ))}
    </Frame>
  );
}
