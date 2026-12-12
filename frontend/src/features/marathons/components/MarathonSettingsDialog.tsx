import { zodResolver } from "@hookform/resolvers/zod";
import { useEffect } from "react";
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
import type { Marathon } from "@/lib/bindings";
import { errorMessage, isErrorCode } from "@/lib/errors";
import { formatPlacePoints, SCORINGS } from "../lib";
import { useCreateMarathon, useDefaultPlacePoints, useUpdateMarathon } from "../queries";
import {
  defaultMarathonForm,
  type MarathonFormField,
  type MarathonFormValues,
  marathonFieldOfError,
  marathonFormSchema,
  marathonFormValuesOf,
  toMarathonInput,
} from "../schemas";

type Props = {
  open: boolean;
  /** `null` creates a new marathon; otherwise edits this one. */
  marathon: Marathon | null;
  onOpenChange: (open: boolean) => void;
  onSaved?: (marathon: Marathon) => void;
};

export function MarathonSettingsDialog({ open, marathon, onOpenChange, onSaved }: Props) {
  const { t } = useTranslation();
  const defaults = useDefaultPlacePoints();
  const create = useCreateMarathon();
  const update = useUpdateMarathon(marathon?.id ?? 0);
  const save = marathon ? update : create;
  // Stable between renders (the query's own data), so the reset below runs only when it arrives.
  const defaultPoints = defaults.data;

  const form = useForm<MarathonFormValues>({
    resolver: zodResolver(marathonFormSchema),
    defaultValues: defaultMarathonForm(defaultPoints ?? []),
    mode: "onTouched",
  });

  useEffect(() => {
    if (open) {
      form.reset(
        marathon
          ? marathonFormValuesOf(marathon.settings)
          : defaultMarathonForm(defaultPoints ?? []),
      );
      create.reset();
      update.reset();
    }
    // Reset when opened, or once the defaults arrive for a new marathon.
  }, [open, marathon, defaultPoints, form, create.reset, update.reset]);

  const onSubmit = form.handleSubmit(async (values) => {
    try {
      const saved = await save.mutateAsync(toMarathonInput(values));
      onOpenChange(false);
      onSaved?.(saved);
    } catch (error) {
      const field = isErrorCode(error) ? marathonFieldOfError(error) : null;
      if (field) form.setError(field, { message: `errors.${error}` });
    }
  });

  const formError =
    save.isError && !(isErrorCode(save.error) && marathonFieldOfError(save.error))
      ? errorMessage(t, save.error)
      : null;
  const errorOf = (name: MarathonFormField) => {
    const message = form.formState.errors[name]?.message;
    return message ? (
      <p id={`marathon-${name}-error`} className="text-destructive text-sm">
        {t(message)}
      </p>
    ) : null;
  };
  const invalid = (name: MarathonFormField) =>
    form.formState.errors[name]
      ? { "aria-invalid": true, "aria-describedby": `marathon-${name}-error` }
      : {};

  const scoring = form.watch("scoring");

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-lg">
        <form onSubmit={onSubmit} noValidate className="grid gap-5">
          <DialogHeader>
            <DialogTitle>
              {marathon ? t("marathons.form.editTitle") : t("marathons.form.newTitle")}
            </DialogTitle>
            <DialogDescription>{t("marathons.form.description")}</DialogDescription>
          </DialogHeader>

          <div className="grid gap-1.5">
            <Label htmlFor="marathon-name">{t("marathons.form.name")}</Label>
            <Input id="marathon-name" {...invalid("name")} {...form.register("name")} />
            {errorOf("name")}
          </div>

          <div className="grid gap-1.5">
            <Label htmlFor="marathon-scoring">{t("marathons.form.scoring")}</Label>
            <Controller
              control={form.control}
              name="scoring"
              render={({ field }) => (
                <Select value={field.value} onValueChange={field.onChange}>
                  <SelectTrigger id="marathon-scoring" className="w-full">
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {SCORINGS.map((s) => (
                      <SelectItem key={s} value={s}>
                        {t(`marathons.scoring.${s}`)}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              )}
            />
            <p className="text-muted-foreground text-sm">{t(`marathons.scoring.${scoring}Help`)}</p>
          </div>

          {scoring === "placePoints" && (
            <div className="grid gap-1.5">
              <Label htmlFor="marathon-placePoints">{t("marathons.form.placePoints")}</Label>
              <Input
                id="marathon-placePoints"
                inputMode="numeric"
                {...invalid("placePoints")}
                {...form.register("placePoints")}
              />
              <p className="text-muted-foreground text-sm">{t("marathons.form.placePointsHelp")}</p>
              {errorOf("placePoints")}
              <div>
                <Button
                  type="button"
                  variant="link"
                  size="sm"
                  className="h-auto px-0"
                  onClick={() =>
                    form.setValue("placePoints", formatPlacePoints(defaultPoints ?? []), {
                      shouldValidate: true,
                    })
                  }
                >
                  {t("marathons.form.placePointsDefault")}
                </Button>
              </div>
            </div>
          )}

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
              {marathon ? t("common.save") : t("marathons.form.create")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
