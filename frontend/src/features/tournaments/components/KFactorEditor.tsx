import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import type { RatingReport_Serialize as RatingReport } from "@/lib/bindings";
import { parseKFactor } from "../ratings";

type Props = {
  report: RatingReport;
  name: string;
  busy: boolean;
  /** A K from 1 to 40, or `null` to go back to the suggestion. */
  onSet: (k: number | null) => void;
};

const QUICK = [10, 20, 40] as const;

/** Shows K (confirmed or suggested, and after the 700 cap) and lets the arbiter set it. */
export function KFactorEditor({ report, name, busy, onSet }: Props) {
  const { t } = useTranslation();
  const [custom, setCustom] = useState("");
  const [invalid, setInvalid] = useState(false);
  if (report.kFactorBeforeCap === null) return <span className="text-muted-foreground">—</span>;
  const k = report.kFactorBeforeCap;
  const capped = report.kFactor !== null && report.kFactor !== k;

  const submitCustom = () => {
    const value = parseKFactor(custom);
    setInvalid(value === null);
    if (value !== null) {
      onSet(value);
      setCustom("");
    }
  };

  return (
    <div className="grid gap-1.5">
      <div className="flex flex-wrap items-baseline gap-2">
        <span className="font-semibold tabular-nums">{k}</span>
        <span
          className={report.kConfirmed ? "text-muted-foreground text-xs" : "text-amber-400 text-xs"}
        >
          {report.kConfirmed ? t("ratings.kConfirmed") : t("ratings.kSuggested")}
        </span>
        {capped && (
          <span className="text-muted-foreground text-xs">
            {t("ratings.kCapped", { k: report.kFactor })}
          </span>
        )}
      </div>
      <div className="flex flex-wrap items-center gap-1">
        {QUICK.map((value) => (
          <Button
            key={value}
            variant={report.kConfirmed && k === value ? "secondary" : "outline"}
            size="sm"
            className="h-7 px-2 tabular-nums"
            disabled={busy}
            aria-label={t("ratings.setK", { name, k: value })}
            onClick={() => onSet(value)}
          >
            {value}
          </Button>
        ))}
        <Input
          className="h-7 w-14 px-2 text-right tabular-nums"
          inputMode="numeric"
          autoComplete="off"
          aria-label={t("ratings.customK", { name })}
          aria-invalid={invalid || undefined}
          value={custom}
          disabled={busy}
          onChange={(e) => {
            setCustom(e.target.value);
            setInvalid(false);
          }}
          onKeyDown={(e) => {
            if (e.key === "Enter") submitCustom();
          }}
          onBlur={() => custom.trim() && submitCustom()}
        />
        {report.kConfirmed && report.suggestedKFactor !== null && (
          <Button
            variant="ghost"
            size="sm"
            className="h-7 px-2 text-xs"
            disabled={busy}
            onClick={() => onSet(null)}
          >
            {t("ratings.useSuggested", { k: report.suggestedKFactor })}
          </Button>
        )}
      </div>
      {invalid && <p className="text-destructive text-xs">{t("ratings.kInvalid")}</p>}
    </div>
  );
}
