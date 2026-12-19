import { cn } from "cn";
import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { PlayerId } from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { compareNames, displayName } from "@/lib/names";
import { RATING_KINDS, ratingChange } from "../lib";
import { useApplyRatingUpdates, usePlayers, useRatingUpdates } from "../queries";
import { NameMatches } from "./NameMatches";

type Props = { open: boolean; onOpenChange: (open: boolean) => void };

/**
 * Compares the club's players with the imported FIDE list (by FIDE ID), shows
 * every rating that would change, and updates the ones left ticked.
 */
export function RatingUpdatesDialog({ open, onOpenChange }: Props) {
  const { t } = useTranslation();
  const preview = useRatingUpdates(open);
  const players = usePlayers();
  const apply = useApplyRatingUpdates();
  const [chosen, setChosen] = useState<Set<PlayerId>>(new Set());

  const byId = useMemo(
    () => new Map((players.data ?? []).map((p) => [p.id, p.details])),
    [players.data],
  );
  const updates = useMemo(
    () =>
      [...(preview.data?.updates ?? [])].sort((a, b) => {
        const pa = byId.get(a.player);
        const pb = byId.get(b.player);
        return pa && pb ? compareNames(pa, pb) : 0;
      }),
    [preview.data, byId],
  );

  // Everything ticked each time a fresh comparison arrives.
  useEffect(() => {
    setChosen(new Set(preview.data?.updates.map((u) => u.player) ?? []));
  }, [preview.data]);
  useEffect(() => {
    if (open) apply.reset();
  }, [open, apply.reset]);

  const toggle = (id: PlayerId) =>
    setChosen((set) => {
      const next = new Set(set);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  const notInList = (preview.data?.notInList ?? [])
    .map((id) => byId.get(id))
    .filter((p) => p !== undefined);

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-3xl">
        <DialogHeader>
          <DialogTitle>{t("players.ratingUpdates.title")}</DialogTitle>
          <DialogDescription>{t("players.ratingUpdates.description")}</DialogDescription>
        </DialogHeader>

        {preview.isPending && <p className="text-muted-foreground">{t("app.loading")}</p>}
        {preview.isError && (
          <p role="alert" className="text-destructive text-sm">
            {errorMessage(t, preview.error)}
          </p>
        )}
        {apply.isSuccess && (
          <p role="status" className="text-sm text-success">
            {t("players.ratingUpdates.done", { count: apply.data })}
          </p>
        )}

        {preview.data && (
          <div className="grid gap-3 text-sm">
            {updates.length === 0 ? (
              <p className="text-muted-foreground">{t("players.ratingUpdates.upToDate")}</p>
            ) : (
              <div className="max-h-80 overflow-y-auto rounded-md border">
                <table className="w-full">
                  <thead className="sticky top-0 bg-background text-muted-foreground">
                    <tr>
                      <th className="w-8 px-2 py-1.5">
                        <span className="sr-only">{t("players.ratingUpdates.update")}</span>
                      </th>
                      <th className="px-2 py-1.5 text-left font-medium">
                        {t("players.columns.name")}
                      </th>
                      {RATING_KINDS.map((kind) => (
                        <th key={kind} className="px-2 py-1.5 text-right font-medium">
                          {t(`players.form.${kind}Rating`)}
                        </th>
                      ))}
                    </tr>
                  </thead>
                  <tbody>
                    {updates.map((u) => {
                      const p = byId.get(u.player);
                      const name = p ? displayName(p) : "";
                      return (
                        <tr key={u.player} className="border-t">
                          <td className="px-2 py-1.5">
                            <input
                              type="checkbox"
                              className="size-4 accent-primary"
                              checked={chosen.has(u.player)}
                              onChange={() => toggle(u.player)}
                              aria-label={t("players.ratingUpdates.select", { name })}
                            />
                          </td>
                          <td className="px-2 py-1.5">{name}</td>
                          {RATING_KINDS.map((kind) => {
                            const before = u.before[kind];
                            const after = u.after[kind];
                            return (
                              <td
                                key={kind}
                                className={cn(
                                  "whitespace-nowrap px-2 py-1.5 text-right tabular-nums",
                                  before === after ? "text-muted-foreground" : "font-medium",
                                )}
                              >
                                {ratingChange(before, after)}
                              </td>
                            );
                          })}
                        </tr>
                      );
                    })}
                  </tbody>
                </table>
              </div>
            )}
            <p className="text-muted-foreground">
              {t("players.ratingUpdates.unchanged", { count: preview.data.unchanged })}
            </p>
            {notInList.length > 0 && (
              <p className="text-muted-foreground">
                {t("players.ratingUpdates.notInList", { count: notInList.length })}{" "}
                {notInList.map(displayName).join("; ")}
              </p>
            )}
            {preview.data.nameMatches.length > 0 && (
              <NameMatches
                key={preview.dataUpdatedAt}
                matches={preview.data.nameMatches}
                players={byId}
              />
            )}
          </div>
        )}

        {apply.isError && (
          <p role="alert" className="text-destructive text-sm">
            {errorMessage(t, apply.error)}
          </p>
        )}

        <DialogFooter>
          <Button type="button" variant="outline" onClick={() => onOpenChange(false)}>
            {t("common.close")}
          </Button>
          <Button
            type="button"
            disabled={chosen.size === 0 || apply.isPending}
            onClick={() => apply.mutate([...chosen])}
          >
            {t("players.ratingUpdates.apply", { count: chosen.size })}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
