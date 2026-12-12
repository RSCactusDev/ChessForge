import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { Button } from "@/components/ui/button";
import type { Player_Serialize as Player } from "@/lib/bindings";
import { errorMessage } from "@/lib/errors";
import { displayName } from "../lib";
import { useDeletePlayer } from "../queries";

type Props = {
  /** The player to delete; `null` closes the dialog. */
  player: Player | null;
  onClose: () => void;
};

export function DeletePlayerDialog({ player, onClose }: Props) {
  const { t } = useTranslation();
  const remove = useDeletePlayer();

  useEffect(() => {
    if (player) remove.reset();
  }, [player, remove.reset]);

  return (
    <AlertDialog open={player !== null} onOpenChange={(open) => !open && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("players.deleteDialog.title")}</AlertDialogTitle>
          <AlertDialogDescription>
            {player && t("players.deleteDialog.description", { name: displayName(player) })}
          </AlertDialogDescription>
        </AlertDialogHeader>
        {remove.isError && (
          <p role="alert" className="text-destructive text-sm">
            {errorMessage(t, remove.error)}
          </p>
        )}
        <AlertDialogFooter>
          <AlertDialogCancel>{t("common.cancel")}</AlertDialogCancel>
          {/* A plain button, so the dialog stays open if deleting fails. */}
          <Button
            variant="destructive"
            disabled={remove.isPending}
            onClick={() => player && remove.mutate(player.id, { onSuccess: onClose })}
          >
            {t("players.deleteDialog.confirm")}
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
