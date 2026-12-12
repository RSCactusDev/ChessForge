import { Moon, Sun } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { errorMessage } from "@/lib/errors";
import { DEFAULT_THEME, otherTheme } from "@/lib/theme";
import { useSetTheme, useTheme } from "../queries";

/** Sun/moon button: switches between dark and light, and saves the choice. */
export function ThemeToggle() {
  const { t } = useTranslation();
  const { data: theme = DEFAULT_THEME } = useTheme();
  const setTheme = useSetTheme();
  const label = theme === "dark" ? t("header.toLight") : t("header.toDark");

  return (
    <div className="flex items-center gap-2">
      {setTheme.isError && (
        <span role="alert" className="text-destructive text-sm">
          {errorMessage(t, setTheme.error)}
        </span>
      )}
      <Button
        variant="outline"
        size="icon-sm"
        aria-label={label}
        title={label}
        disabled={setTheme.isPending}
        onClick={() => setTheme.mutate(otherTheme(theme))}
      >
        {theme === "dark" ? <Sun /> : <Moon />}
      </Button>
    </div>
  );
}
