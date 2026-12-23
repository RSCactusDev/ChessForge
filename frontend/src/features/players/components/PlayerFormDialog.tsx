import { zodResolver } from "@hookform/resolvers/zod";
import { useEffect, useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { useTranslation } from "react-i18next";
import { SyncNamesDialog } from "@/components/SyncNamesDialog";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import type { EntryNameDifference, Player_Serialize as Player } from "@/lib/bindings";
import { fetchEntryNameDifferences } from "@/lib/entryNames";
import { errorMessage, isErrorCode } from "@/lib/errors";
import { useSavePlayer } from "../queries";
import {
  emptyPlayerForm,
  fieldOfError,
  formValuesFromFide,
  formValuesOf,
  NONE,
  type PlayerFormField,
  type PlayerFormValues,
  playerFormSchema,
  SEXES,
  TITLES,
  toPlayerInput,
} from "../schemas";
import { FideSearch } from "./FideSearch";

type Props = {
  /** Open the dialog: `null` adds a new player, a player edits that one. */
  open: boolean;
  player: Player | null;
  onOpenChange: (open: boolean) => void;
  /** Told about the player just saved (e.g. to enter a new player in a tournament). */
  onSaved?: (player: Player) => void;
};

export function PlayerFormDialog({ open, player, onOpenChange, onSaved }: Props) {
  const { t } = useTranslation();
  const save = useSavePlayer();
  // After a rename: started or finished tournaments still using the old name.
  const [renamed, setRenamed] = useState<{
    name: string;
    differences: EntryNameDifference[];
  } | null>(null);
  const form = useForm<PlayerFormValues>({
    resolver: zodResolver(playerFormSchema),
    defaultValues: emptyPlayerForm,
    mode: "onTouched",
  });

  // Fresh values each time the dialog opens.
  useEffect(() => {
    if (open) {
      form.reset(player ? formValuesOf(player) : emptyPlayerForm);
      save.reset();
    }
  }, [open, player, form, save.reset]);

  const onSubmit = form.handleSubmit(async (values) => {
    try {
      const input = toPlayerInput(values);
      const saved = await save.mutateAsync({ id: player?.id ?? null, input });
      onOpenChange(false);
      onSaved?.(saved);
      const d = player?.details;
      const detailsChanged =
        player !== null &&
        d !== undefined &&
        (d.surname !== input.surname ||
          d.firstName !== input.firstName ||
          d.city !== input.city ||
          d.club !== input.club ||
          d.birthYear !== input.birthYear ||
          d.sex !== input.sex);
      if (detailsChanged) {
        const differences = await fetchEntryNameDifferences(player.id).catch(() => []);
        if (differences.length > 0) {
          setRenamed({ name: `${input.surname}, ${input.firstName}`, differences });
        }
      }
    } catch (error) {
      const field = isErrorCode(error) ? fieldOfError(error) : null;
      if (field) form.setError(field, { message: `errors.${error}` });
    }
  });

  // Errors that belong to no single field are shown above the buttons.
  const formError =
    save.isError && !(isErrorCode(save.error) && fieldOfError(save.error))
      ? errorMessage(t, save.error)
      : null;

  const field = (
    name: PlayerFormField,
    label: string,
    props: React.ComponentProps<typeof Input> = {},
  ) => {
    const error = form.formState.errors[name]?.message;
    return (
      <div className="grid gap-1.5">
        <Label htmlFor={`player-${name}`}>{label}</Label>
        <Input
          id={`player-${name}`}
          aria-invalid={error ? true : undefined}
          aria-describedby={error ? `player-${name}-error` : undefined}
          {...props}
          {...form.register(name)}
        />
        {error && (
          <p id={`player-${name}-error`} className="text-destructive text-sm">
            {t(error)}
          </p>
        )}
      </div>
    );
  };
  const digits = { inputMode: "numeric", autoComplete: "off" } as const;

  return (
    <>
      <SyncNamesDialog
        open={renamed !== null}
        onOpenChange={(o) => {
          if (!o) setRenamed(null);
        }}
        differences={renamed?.differences ?? []}
        mode="player"
        name={renamed?.name}
      />
      <Dialog open={open} onOpenChange={onOpenChange}>
        <DialogContent className="sm:max-w-xl">
          <form onSubmit={onSubmit} noValidate className="grid gap-5">
            <DialogHeader>
              <DialogTitle>
                {player ? t("players.form.editTitle") : t("players.form.addTitle")}
              </DialogTitle>
              <DialogDescription>{t("players.form.description")}</DialogDescription>
            </DialogHeader>

            {player === null && (
              <FideSearch
                onPick={(p) => {
                  form.reset(formValuesFromFide(p));
                  save.reset();
                  // Names without a comma in the FIDE list have no first name.
                  if (p.firstName === "") form.setFocus("firstName");
                }}
              />
            )}

            <div className="grid gap-4 sm:grid-cols-2">
              {field("surname", t("players.form.surname"), {
                autoFocus: true,
                autoComplete: "off",
              })}
              {field("firstName", t("players.form.firstName"), { autoComplete: "off" })}
              {field("fideId", t("players.form.fideId"), digits)}
              <div className="grid gap-1.5">
                <Label htmlFor="player-title">{t("players.form.title")}</Label>
                <Controller
                  control={form.control}
                  name="title"
                  render={({ field: f }) => (
                    <Select value={f.value} onValueChange={f.onChange}>
                      <SelectTrigger id="player-title" className="w-full">
                        <SelectValue />
                      </SelectTrigger>
                      <SelectContent>
                        <SelectItem value={NONE}>{t("players.form.noTitle")}</SelectItem>
                        {TITLES.map((title) => (
                          <SelectItem key={title} value={title}>
                            {title}
                          </SelectItem>
                        ))}
                      </SelectContent>
                    </Select>
                  )}
                />
              </div>
            </div>

            <fieldset className="grid gap-2">
              <legend className="mb-1 font-medium text-sm">{t("players.form.ratings")}</legend>
              <div className="grid gap-4 sm:grid-cols-3">
                {field("standardRating", t("players.form.standardRating"), digits)}
                {field("rapidRating", t("players.form.rapidRating"), digits)}
                {field("blitzRating", t("players.form.blitzRating"), digits)}
              </div>
              <p className="text-muted-foreground text-sm">{t("players.form.ratingsHint")}</p>
            </fieldset>

            <div className="grid gap-4 sm:grid-cols-2">
              {field("city", t("players.form.city"), { autoComplete: "off" })}
              {field("club", t("players.form.club"), { autoComplete: "off" })}
            </div>

            <div className="grid gap-4 sm:grid-cols-3">
              {field("birthYear", t("players.form.birthYear"), digits)}
              <div className="grid gap-1.5">
                <Label htmlFor="player-sex">{t("players.form.sex")}</Label>
                <Controller
                  control={form.control}
                  name="sex"
                  render={({ field: f }) => (
                    <Select value={f.value} onValueChange={f.onChange}>
                      <SelectTrigger id="player-sex" className="w-full">
                        <SelectValue />
                      </SelectTrigger>
                      <SelectContent>
                        <SelectItem value={NONE}>{t("players.form.sexUnknown")}</SelectItem>
                        {SEXES.map((sex) => (
                          <SelectItem key={sex} value={sex}>
                            {t(`players.sex.${sex}`)}
                          </SelectItem>
                        ))}
                      </SelectContent>
                    </Select>
                  )}
                />
              </div>
            </div>

            {formError && (
              <p role="alert" className="text-destructive text-sm">
                {formError}
              </p>
            )}

            <DialogFooter>
              <Button type="button" variant="outline" onClick={() => onOpenChange(false)}>
                {t("common.cancel")}
              </Button>
              <Button type="submit" disabled={save.isPending}>
                {t("common.save")}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
    </>
  );
}
