import { cn } from "cn";
import { useTranslation } from "react-i18next";
import type { TournamentStatus } from "@/lib/bindings";

const STYLE: Record<TournamentStatus, string> = {
  draft: "border-border text-muted-foreground",
  started: "border-transparent bg-primary text-primary-foreground",
  finished: "border-transparent bg-secondary text-secondary-foreground",
};

export function StatusBadge({ status }: { status: TournamentStatus }) {
  const { t } = useTranslation();
  return (
    <span
      className={cn(
        "inline-flex rounded-full border px-2 py-0.5 font-medium text-xs",
        STYLE[status],
      )}
    >
      {t(`tournaments.status.${status}`)}
    </span>
  );
}
