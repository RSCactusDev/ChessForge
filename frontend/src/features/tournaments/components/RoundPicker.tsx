import { useTranslation } from "react-i18next";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import type { TournamentDetails_Serialize as Tournament } from "@/lib/bindings";

type Props = {
  tournament: Tournament;
  /** `null` = the latest closed round. */
  value: number | null;
  onChange: (round: number | null) => void;
};

const LATEST = "latest";

/** Picks which closed round standings or ratings count up to. Hidden until one is closed. */
export function RoundPicker({ tournament, value, onChange }: Props) {
  const { t } = useTranslation();
  const closed = tournament.rounds.filter((r) => r.status === "closed").map((r) => r.number);
  if (closed.length === 0) return null;
  return (
    <div className="grid gap-1.5">
      <Label htmlFor="after-round">{t("standings.afterRound")}</Label>
      <Select
        value={value === null ? LATEST : String(value)}
        onValueChange={(v) => onChange(v === LATEST ? null : Number(v))}
      >
        <SelectTrigger id="after-round" className="w-60">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value={LATEST}>{t("standings.latest", { number: closed.at(-1) })}</SelectItem>
          {[...closed].reverse().map((n) => (
            <SelectItem key={n} value={String(n)}>
              {t("standings.roundOption", { number: n })}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </div>
  );
}

/** "Counts closed rounds 1–N." for the round actually counted. */
export function CountedRounds({ afterRound }: { afterRound: number }) {
  const { t } = useTranslation();
  return (
    <p className="text-muted-foreground text-sm">
      {afterRound === 0
        ? t("standings.noneClosed")
        : afterRound === 1
          ? t("standings.countingOne")
          : t("standings.counting", { number: afterRound })}
    </p>
  );
}
