import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { errorMessage } from "@/lib/errors";
import { parseRating } from "../lib";
import { useLocalStartRating, useSetLocalStartRating } from "../queries";

/** The local rating a player without a FIDE rating starts with. */
export function StartRatingSetting() {
  const { t } = useTranslation();
  const current = useLocalStartRating();
  const save = useSetLocalStartRating();
  const [text, setText] = useState("");
  useEffect(() => {
    if (current.data !== undefined) setText(String(current.data));
  }, [current.data]);
  const value = parseRating(text);
  const changed = value !== null && value !== current.data;

  return (
    <form
      className="flex flex-wrap items-end gap-2"
      onSubmit={(e) => {
        e.preventDefault();
        if (value !== null) save.mutate(value);
      }}
    >
      <div className="grid gap-1.5">
        <Label htmlFor="local-start-rating">{t("localRatings.startRating")}</Label>
        <Input
          id="local-start-rating"
          inputMode="numeric"
          className="w-28"
          value={text}
          aria-invalid={value === null}
          aria-describedby="local-start-rating-help"
          onChange={(e) => setText(e.target.value)}
        />
      </div>
      <Button type="submit" variant="outline" disabled={!changed || save.isPending}>
        {t("common.save")}
      </Button>
      <p id="local-start-rating-help" className="w-full text-muted-foreground text-sm">
        {value === null ? t("errors.invalidRating") : t("localRatings.startRatingHelp")}
      </p>
      {save.isError && (
        <p role="alert" className="w-full text-destructive text-sm">
          {errorMessage(t, save.error)}
        </p>
      )}
    </form>
  );
}
