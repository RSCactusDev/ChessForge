import { Dices, ListOrdered, PencilLine } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import type { TournamentDetails_Serialize as Tournament } from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { randomSeed } from "../lib";
import { useAssignStartNumbers } from "../queries";
import { ManualNumbersDialog } from "./ManualNumbersDialog";

/** How start numbers were assigned, and (in Draft) the ways to assign them. */
export function SeedingSection({ tournament }: { tournament: Tournament }) {
  const { t } = useTranslation();
  const assign = useAssignStartNumbers(tournament.id);
  const [manual, setManual] = useState(false);
  const draft = tournament.status === "draft";
  const seeding = tournament.seeding;

  const summary =
    seeding === null
      ? t("tournaments.seeding.notAssigned")
      : seeding.method === "byRating"
        ? t("tournaments.seeding.doneByRating")
        : seeding.method === "random"
          ? t("tournaments.seeding.doneRandom", { seed: seeding.seed })
          : t("tournaments.seeding.doneManual");

  return (
    <section className="grid gap-3" aria-labelledby="seeding-title">
      <h2 id="seeding-title" className="font-semibold text-lg">
        {t("tournaments.seeding.title")}
      </h2>
      <p className="text-muted-foreground text-sm">{summary}</p>
      {draft && tournament.players.length > 0 && (
        <div className="flex flex-wrap gap-2">
          <Button
            variant="outline"
            disabled={assign.isPending}
            onClick={() => assign.mutate({ method: "byRating" })}
          >
            <ListOrdered />
            {t("tournaments.seeding.byRating")}
          </Button>
          <Button
            variant="outline"
            disabled={assign.isPending}
            // The domain has no randomness: the seed is drawn here and saved with the result.
            onClick={() => assign.mutate({ method: "random", seed: randomSeed() })}
          >
            <Dices />
            {t("tournaments.seeding.random")}
          </Button>
          <Button variant="outline" disabled={assign.isPending} onClick={() => setManual(true)}>
            <PencilLine />
            {t("tournaments.seeding.manual")}
          </Button>
        </div>
      )}
      {assign.isError && (
        <p role="alert" className="text-destructive text-sm">
          {errorMessage(t, assign.error)}
        </p>
      )}
      <ManualNumbersDialog open={manual} onOpenChange={setManual} tournament={tournament} />
    </section>
  );
}
