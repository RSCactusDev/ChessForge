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
import { errorMessage } from "@/lib/errors";

type Props = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  description: string;
  /** Shown under the description, highlighted; the action is still allowed. */
  warning?: string;
  confirm: string;
  /** The button that closes without doing anything; "Cancel" by default. */
  cancel?: string;
  destructive?: boolean;
  pending: boolean;
  error: unknown;
  onConfirm: () => void;
};

/** A yes/no dialog that stays open (showing the error) if the action fails. */
export function ConfirmDialog(props: Props) {
  const { t } = useTranslation();
  return (
    <AlertDialog open={props.open} onOpenChange={props.onOpenChange}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{props.title}</AlertDialogTitle>
          <AlertDialogDescription>{props.description}</AlertDialogDescription>
        </AlertDialogHeader>
        {props.warning && <p className="text-sm text-warning">{props.warning}</p>}
        {props.error != null && (
          <p role="alert" className="text-destructive text-sm">
            {errorMessage(t, props.error)}
          </p>
        )}
        <AlertDialogFooter>
          <AlertDialogCancel>{props.cancel ?? t("common.cancel")}</AlertDialogCancel>
          <Button
            variant={props.destructive ? "destructive" : "default"}
            disabled={props.pending}
            onClick={props.onConfirm}
          >
            {props.confirm}
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
