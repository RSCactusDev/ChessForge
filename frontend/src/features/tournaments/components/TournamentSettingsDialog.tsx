import { zodResolver } from "@hookform/resolvers/zod";
import { useEffect, useState } from "react";
import { Controller, useForm } from "react-hook-form";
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
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import type { Event, TournamentDetails_Serialize as Tournament } from "@/lib/bindings";
import { errorMessage, isErrorCode } from "@/lib/errors";
import { defaultTiebreaks } from "../lib";
import { useCreateTournament, useUpdateEvent, useUpdateSettings } from "../queries";
import {
  defaultSettingsForm,
  MAX_SWISS_ROUNDS,
  type SettingsFormField,
  type SettingsFormValues,
  settingsFieldOfError,
  settingsFormSchema,
  settingsFormValuesOf,
  toSettingsInput,
} from "../schemas";
import { recommendedMaxRounds, tooManySwissRounds } from "../swiss";
import { Chess960Fields } from "./Chess960Fields";
import { TiebreakList } from "./TiebreakList";

type Props = {
  open: boolean;
  /** `null` creates a new tournament; otherwise edits this one's settings. */
  tournament: Tournament | null;
  onOpenChange: (open: boolean) => void;
  /** Called with the saved tournament. */
  onSaved?: (tournament: Tournament) => void;
  /**
   * The tournament with groups this one belongs to: the name field then edits
   * the shared name, with the group's name beside it (saved for every group).
   */
  event?: Event | null;
};

const SYSTEMS = ["singleRoundRobin", "doubleRoundRobin", "swissDutch"] as const;
const CHESS_TIME_CONTROLS = ["standard", "rapid", "blitz"] as const;
const GAMES = ["chess", "checkers", "mixed", "chess960"] as const;
const FIRST_COLORS = ["lot", "white", "black"] as const;
const ORDERS = ["fideRecommended", "plainBerger"] as const;
const BYE_POINTS = ["zero", "half", "one"] as const;

export function TournamentSettingsDialog({
  open,
  tournament,
  onOpenChange,
  onSaved,
  event = null,
}: Props) {
  const { t } = useTranslation();
  const create = useCreateTournament();
  const update = useUpdateSettings(tournament?.id ?? 0);
  const rename = useUpdateEvent();
  const save = tournament ? update : create;
  const group = tournament && event?.groups.find((g) => g.tournament === tournament.id);
  const [groupName, setGroupName] = useState("");
  const [groupError, setGroupError] = useState<string | null>(null);
  // After the start only descriptive settings may change (domain rule).
  const locked = tournament !== null && tournament.status !== "draft";
  // A started chess tournament keeps its chess time control.
  const savedChess =
    locked && tournament.settings.timeControl !== "checkers"
      ? tournament.settings.timeControl
      : null;

  const form = useForm<SettingsFormValues>({
    resolver: zodResolver(settingsFormSchema),
    defaultValues: defaultSettingsForm(),
    mode: "onTouched",
  });

  useEffect(() => {
    if (open) {
      const values = tournament ? settingsFormValuesOf(tournament.settings) : defaultSettingsForm();
      form.reset(event && group ? { ...values, name: event.name } : values);
      setGroupName(group ? group.name : "");
      setGroupError(null);
      create.reset();
      update.reset();
      rename.reset();
    }
  }, [open, tournament, event, group, form, create.reset, update.reset, rename.reset]);

  const onSubmit = form.handleSubmit(async (values) => {
    try {
      let input = toSettingsInput(values);
      if (event && group) {
        // The shared name and this group's name, saved for every group first.
        const name = values.name.trim();
        const own = groupName.trim();
        if (own === "") {
          setGroupError("errors.groupNameEmpty");
          return;
        }
        setGroupError(null);
        await rename.mutateAsync({
          id: event.id,
          name,
          groups: event.groups.map((g) => (g === group ? { ...g, name: own } : g)),
        });
        input = { ...input, name: `${name} – ${own}` };
      }
      const saved = await save.mutateAsync(input);
      onOpenChange(false);
      onSaved?.(saved);
    } catch (error) {
      const field = isErrorCode(error) ? settingsFieldOfError(error) : null;
      if (field) form.setError(field, { message: `errors.${error}` });
    }
  });

  const formError = rename.isError
    ? errorMessage(t, rename.error)
    : save.isError && !(isErrorCode(save.error) && settingsFieldOfError(save.error))
      ? errorMessage(t, save.error)
      : null;

  const errorOf = (name: SettingsFormField) => {
    const message = form.formState.errors[name]?.message;
    return message ? (
      <p id={`tournament-${name}-error`} className="text-destructive text-sm">
        {t(message)}
      </p>
    ) : null;
  };
  const invalid = (name: SettingsFormField) =>
    form.formState.errors[name]
      ? { "aria-invalid": true, "aria-describedby": `tournament-${name}-error` }
      : {};

  const numberField = (
    name: "swissRounds" | "swissMaxHalfByes" | "swissNoHalfByesLast",
    label: string,
  ) => (
    <div className="grid gap-1.5">
      <Label htmlFor={`tournament-${name}`}>{label}</Label>
      <Input
        id={`tournament-${name}`}
        type="number"
        inputMode="numeric"
        min={name === "swissRounds" ? 1 : 0}
        max={MAX_SWISS_ROUNDS}
        disabled={locked}
        {...invalid(name)}
        {...form.register(name, { valueAsNumber: true })}
      />
      {errorOf(name)}
    </div>
  );

  const textField = (
    name: "name" | "place" | "timeControlText" | "startDate" | "endDate",
    label: string,
    props: React.ComponentProps<typeof Input> = {},
  ) => (
    <div className="grid gap-1.5">
      <Label htmlFor={`tournament-${name}`}>{label}</Label>
      <Input id={`tournament-${name}`} {...invalid(name)} {...props} {...form.register(name)} />
      {errorOf(name)}
    </div>
  );

  const selectField = <V extends string>(
    name:
      | "timeControl"
      | "pairingSystem"
      | "doubleRoundRobinOrder"
      | "byePoints"
      | "swissFirstColor",
    label: string,
    options: readonly V[],
    optionLabel: (value: V) => string,
    onChanged?: (value: V) => void,
    /** Options still allowed once the tournament has started (else the field is locked). */
    afterStart?: readonly V[],
  ) => (
    <div className="grid gap-1.5">
      <Label htmlFor={`tournament-${name}`}>{label}</Label>
      <Controller
        control={form.control}
        name={name}
        render={({ field }) => (
          <Select
            value={field.value}
            onValueChange={(value) => {
              field.onChange(value);
              onChanged?.(value as V);
            }}
            disabled={locked && afterStart === undefined}
          >
            <SelectTrigger id={`tournament-${name}`} className="w-full">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {(locked && afterStart ? afterStart : options).map((option) => (
                <SelectItem key={option} value={option}>
                  {optionLabel(option)}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        )}
      />
    </div>
  );

  const system = form.watch("pairingSystem");
  const game =
    form.watch("timeControl") === "checkers"
      ? "checkers"
      : form.watch("mixedGames")
        ? "mixed"
        : form.watch("chess960")
          ? "chess960"
          : "chess";
  const isDouble = system === "doubleRoundRobin";
  const isSwiss = system === "swissDutch";
  const swissRounds = form.watch("swissRounds");
  const playerCount = tournament?.players.length ?? 0;

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-2xl">
        <form onSubmit={onSubmit} noValidate className="grid gap-5">
          <DialogHeader>
            <DialogTitle>
              {tournament ? t("tournaments.form.editTitle") : t("tournaments.form.newTitle")}
            </DialogTitle>
            <DialogDescription>
              {locked
                ? t("tournaments.form.descriptionStarted")
                : t("tournaments.form.description")}
            </DialogDescription>
          </DialogHeader>

          <div className="grid gap-4 sm:grid-cols-2">
            <div className="grid gap-1.5 sm:col-span-2">
              <Label id="tournament-game-label">{t("tournaments.form.game")}</Label>
              <ToggleGroup
                type="single"
                variant="outline"
                aria-labelledby="tournament-game-label"
                className="w-fit max-w-full flex-wrap"
                value={game}
                onValueChange={(value) => {
                  if (!value) return;
                  form.setValue("mixedGames", value === "mixed");
                  form.setValue("chess960", value === "chess960");
                  if (value === "checkers") form.setValue("timeControl", "checkers");
                  else if (form.getValues("timeControl") === "checkers")
                    form.setValue("timeControl", savedChess ?? "standard");
                }}
              >
                {GAMES.map((g) => (
                  <ToggleGroupItem
                    key={g}
                    value={g}
                    // Chess960 is fixed once the tournament has started.
                    disabled={locked && (g === "chess960") !== (game === "chess960")}
                    className="px-4 data-[state=on]:border-success data-[state=on]:bg-success data-[state=on]:font-semibold data-[state=on]:text-success-foreground data-[state=on]:hover:bg-success/90 data-[state=on]:hover:text-success-foreground"
                  >
                    {t(`tournaments.game.${g}`)}
                  </ToggleGroupItem>
                ))}
              </ToggleGroup>
            </div>
            {game === "chess960" && <Chess960Fields form={form} locked={locked} />}
            <div className="sm:col-span-2">
              {textField("name", event && group ? t("groups.name") : t("tournaments.form.name"), {
                autoFocus: true,
                autoComplete: "off",
              })}
            </div>
            {event && group && (
              <div className="grid gap-1.5 sm:col-span-2">
                <Label htmlFor="tournament-groupName">{t("groups.thisGroup")}</Label>
                <Input
                  id="tournament-groupName"
                  autoComplete="off"
                  value={groupName}
                  onChange={(e) => setGroupName(e.target.value)}
                  aria-invalid={groupError ? true : undefined}
                />
                <p
                  className={
                    groupError ? "text-destructive text-sm" : "text-muted-foreground text-sm"
                  }
                >
                  {groupError ? t(groupError) : t("groups.sharedNameHint")}
                </p>
              </div>
            )}
            {textField("place", t("tournaments.form.place"), { autoComplete: "off" })}
            <div />
            {textField("startDate", t("tournaments.form.startDate"), { type: "date" })}
            {textField("endDate", t("tournaments.form.endDate"), { type: "date" })}
            {game !== "checkers" ? (
              selectField(
                "timeControl",
                t("tournaments.form.timeControl"),
                CHESS_TIME_CONTROLS,
                (v) => t(`tournaments.timeControl.${v}`),
                undefined,
                // After the start the chess time control stays (a switch to or
                // from checkers is allowed; from checkers, any).
                savedChess ? [savedChess] : CHESS_TIME_CONTROLS,
              )
            ) : (
              <div />
            )}
            {textField("timeControlText", t("tournaments.form.timeControlText"), {
              autoComplete: "off",
              placeholder: t("tournaments.form.timeControlTextPlaceholder"),
            })}
            {selectField(
              "pairingSystem",
              t("tournaments.form.pairingSystem"),
              SYSTEMS,
              (v) => t(`tournaments.pairingSystem.${v}`),
              (v) => {
                // FIDE gives a pairing-allocated bye 1 point in a Swiss.
                form.setValue("byePoints", v === "swissDutch" ? "one" : "zero");
                // Each system has its own tiebreaks (Buchholz is Swiss only).
                form.setValue("tiebreaks", defaultTiebreaks(v));
              },
            )}
            {selectField("byePoints", t("tournaments.form.byePoints"), BYE_POINTS, (v) =>
              t(`tournaments.byePoints.${v}`),
            )}
            {isSwiss && (
              <fieldset className="grid gap-4 rounded-md border p-4 sm:col-span-2 sm:grid-cols-2">
                <legend className="px-1 font-medium text-sm">{t("tournaments.form.swiss")}</legend>
                <div className="grid gap-1.5">
                  {numberField("swissRounds", t("tournaments.form.swissRounds"))}
                  {tooManySwissRounds(swissRounds, playerCount) && (
                    <p className="text-warning text-xs">
                      {t("tournaments.swissRoundsWarning", {
                        players: playerCount,
                        count: recommendedMaxRounds(playerCount),
                      })}
                    </p>
                  )}
                </div>
                {selectField(
                  "swissFirstColor",
                  t("tournaments.form.firstColor"),
                  FIRST_COLORS,
                  (v) => t(`tournaments.firstColor.${v}`),
                )}
                {numberField("swissMaxHalfByes", t("tournaments.form.maxHalfByes"))}
                {numberField("swissNoHalfByesLast", t("tournaments.form.noHalfByesLast"))}
                <p className="text-muted-foreground text-sm sm:col-span-2">
                  {t("tournaments.form.swissHint")}
                </p>
              </fieldset>
            )}
            {isDouble && (
              <div className="sm:col-span-2">
                {selectField(
                  "doubleRoundRobinOrder",
                  t("tournaments.form.roundOrder"),
                  ORDERS,
                  (v) => t(`tournaments.roundOrder.${v}`),
                )}
              </div>
            )}
          </div>

          <div className="grid gap-1.5">
            <Label htmlFor="tournament-tiebreaks">{t("tournaments.form.tiebreaks")}</Label>
            <Controller
              control={form.control}
              name="tiebreaks"
              render={({ field }) => (
                <TiebreakList
                  id="tournament-tiebreaks"
                  value={field.value}
                  onChange={field.onChange}
                  system={system}
                  disabled={locked}
                />
              )}
            />
            {errorOf("tiebreaks")}
          </div>

          {/* Can change at any time, even after the end: local ratings are recalculated. */}
          <label className="flex cursor-pointer items-start gap-2 text-sm">
            <input
              type="checkbox"
              className="mt-0.5 size-4 accent-primary"
              {...form.register("ratedLocally")}
            />
            <span>
              {t("tournaments.form.ratedLocally")}
              <span className="block text-muted-foreground">
                {t("tournaments.form.ratedLocallyHint")}
              </span>
            </span>
          </label>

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
              {tournament ? t("common.save") : t("tournaments.form.create")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
