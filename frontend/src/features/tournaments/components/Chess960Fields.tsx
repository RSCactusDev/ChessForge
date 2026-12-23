import { Dices } from "lucide-react";
import { type UseFormReturn, useFormState } from "react-hook-form";
import { useTranslation } from "react-i18next";
import { MiniBoard, pieceLetters } from "@/components/MiniBoard";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { drawStartPosition, MAX_START_POSITION } from "@/lib/chessPieces";
import { useStartPosition } from "../queries";
import type { SettingsFormValues } from "../schemas";

type Props = {
  form: UseFormReturn<SettingsFormValues>;
  /** The tournament has started: only shown. */
  locked: boolean;
};

/** Chess960 settings: how positions are chosen, with the position on a small board. */
export function Chess960Fields({ form, locked }: Props) {
  const { t } = useTranslation();
  const same = form.watch("samePosition");
  const number = form.watch("startPosition");
  const board = useStartPosition(number).data;
  // A started tournament with a new position each round shows them on its rounds.
  const position = locked && !same ? undefined : board;
  const { errors } = useFormState({ control: form.control });
  const error = errors.startPosition?.message;

  return (
    <fieldset className="grid gap-4 rounded-md border p-4 sm:col-span-2">
      <legend className="px-1 font-medium text-sm">{t("chess960.title")}</legend>
      <ToggleGroup
        type="single"
        variant="outline"
        aria-label={t("chess960.title")}
        className="w-fit"
        value={same ? "same" : "each"}
        disabled={locked}
        onValueChange={(value) => {
          if (value) form.setValue("samePosition", value === "same");
        }}
      >
        {(["each", "same"] as const).map((mode) => (
          <ToggleGroupItem
            key={mode}
            value={mode}
            className="px-4 data-[state=on]:border-success data-[state=on]:bg-success data-[state=on]:font-semibold data-[state=on]:text-success-foreground data-[state=on]:hover:bg-success/90 data-[state=on]:hover:text-success-foreground"
          >
            {t(`chess960.mode.${mode}`)}
          </ToggleGroupItem>
        ))}
      </ToggleGroup>
      <div className="flex flex-wrap items-start gap-4">
        {position && <MiniBoard position={position} />}
        <div className="grid min-w-52 flex-1 content-start gap-3">
          {same ? (
            <div className="grid gap-1.5">
              <Label htmlFor="tournament-startPosition">{t("chess960.number")}</Label>
              <div className="flex gap-2">
                <Input
                  id="tournament-startPosition"
                  type="number"
                  inputMode="numeric"
                  min={0}
                  max={MAX_START_POSITION}
                  className="w-24"
                  disabled={locked}
                  aria-invalid={error ? true : undefined}
                  aria-describedby={error ? "tournament-startPosition-error" : undefined}
                  {...form.register("startPosition", { valueAsNumber: true })}
                />
                {!locked && (
                  <Button
                    type="button"
                    variant="outline"
                    onClick={() =>
                      form.setValue("startPosition", drawStartPosition(), { shouldValidate: true })
                    }
                  >
                    <Dices />
                    {t("chess960.draw")}
                  </Button>
                )}
              </div>
              {error && (
                <p id="tournament-startPosition-error" className="text-destructive text-sm">
                  {t(error)}
                </p>
              )}
            </div>
          ) : (
            position && (
              <p className="font-medium text-sm">
                {t("chess960.example", { number: position.number })}
              </p>
            )
          )}
          {position && (
            <p className="text-sm tracking-widest">{pieceLetters(position.backRank, t)}</p>
          )}
          <p className="text-muted-foreground text-sm">
            {t(same ? "chess960.sameHint" : "chess960.eachHint")}
          </p>
        </div>
      </div>
    </fieldset>
  );
}
