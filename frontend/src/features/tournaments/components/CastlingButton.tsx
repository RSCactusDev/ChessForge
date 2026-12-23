import { CircleHelp } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";

/** Opens and closes the castling animation beside a Chess960 board. */
export function CastlingButton({ open, onToggle }: { open: boolean; onToggle: () => void }) {
  const { t } = useTranslation();
  return (
    <Button
      type="button"
      variant="outline"
      className="w-fit"
      aria-expanded={open}
      onClick={onToggle}
    >
      <CircleHelp />
      {t(open ? "chess960.castling.hide" : "chess960.castling.title")}
    </Button>
  );
}
