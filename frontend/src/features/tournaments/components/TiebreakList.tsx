import { ArrowDown, ArrowUp, Plus, RotateCcw, X } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import type { PairingSystem, Tiebreak } from "@/lib/bindings";
import { defaultTiebreaks, moveItem, unusedTiebreaks } from "../lib";

type Props = {
  id: string;
  value: Tiebreak[];
  onChange: (value: Tiebreak[]) => void;
  /** Decides which tiebreaks can be added and the default order. */
  system: PairingSystem;
  disabled?: boolean;
};

/** An ordered list of tiebreaks: add, remove, move up and down. No duplicates. */
export function TiebreakList({ id, value, onChange, system, disabled = false }: Props) {
  const { t } = useTranslation();
  const unused = unusedTiebreaks(value, system);
  const name = (tb: Tiebreak) => t(`tournaments.tiebreak.${tb}`);

  return (
    <div className="grid gap-2">
      {value.length === 0 ? (
        <p className="text-muted-foreground text-sm">{t("tournaments.form.noTiebreaks")}</p>
      ) : (
        <ol id={id} className="grid gap-1">
          {value.map((tb, index) => (
            <li key={tb} className="flex items-center gap-2 rounded-md border px-3 py-1.5 text-sm">
              <span className="w-5 text-muted-foreground tabular-nums">{index + 1}.</span>
              <span className="flex-1">{name(tb)}</span>
              {!disabled && (
                <>
                  <Button
                    type="button"
                    variant="ghost"
                    size="icon"
                    className="size-7"
                    disabled={index === 0}
                    aria-label={t("tournaments.form.moveUp", { name: name(tb) })}
                    onClick={() => onChange(moveItem(value, index, -1))}
                  >
                    <ArrowUp />
                  </Button>
                  <Button
                    type="button"
                    variant="ghost"
                    size="icon"
                    className="size-7"
                    disabled={index === value.length - 1}
                    aria-label={t("tournaments.form.moveDown", { name: name(tb) })}
                    onClick={() => onChange(moveItem(value, index, 1))}
                  >
                    <ArrowDown />
                  </Button>
                  <Button
                    type="button"
                    variant="ghost"
                    size="icon"
                    className="size-7"
                    aria-label={t("tournaments.form.remove", { name: name(tb) })}
                    onClick={() => onChange(value.filter((other) => other !== tb))}
                  >
                    <X />
                  </Button>
                </>
              )}
            </li>
          ))}
        </ol>
      )}
      {!disabled && (
        <div className="flex flex-wrap gap-2">
          {unused.length > 0 && (
            // Keyed by the list, so the picker resets to its placeholder after each add.
            <Select key={value.join()} onValueChange={(tb) => onChange([...value, tb as Tiebreak])}>
              <SelectTrigger size="sm" className="w-auto">
                <Plus className="size-4" aria-hidden />
                <SelectValue placeholder={t("tournaments.form.addTiebreak")} />
              </SelectTrigger>
              <SelectContent>
                {unused.map((tb) => (
                  <SelectItem key={tb} value={tb}>
                    {name(tb)}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}
          <Button
            type="button"
            variant="ghost"
            size="sm"
            onClick={() => onChange(defaultTiebreaks(system))}
          >
            <RotateCcw />
            {t("tournaments.form.resetTiebreaks")}
          </Button>
        </div>
      )}
    </div>
  );
}
