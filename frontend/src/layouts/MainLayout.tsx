import { cn } from "cn";
import { useTranslation } from "react-i18next";
import { NavLink, Outlet } from "react-router";
import { AboutDialog } from "@/features/settings/components/AboutDialog";
import { DataDialog } from "@/features/settings/components/DataDialog";
import { LanguageSwitcher } from "@/features/settings/components/LanguageSwitcher";
import { ThemeToggle } from "@/features/settings/components/ThemeToggle";

export function MainLayout() {
  const { t } = useTranslation();
  return (
    <div className="flex min-h-screen flex-col">
      <header className="flex items-center justify-between border-b px-6 py-3">
        <div className="flex items-center gap-6">
          <span className="font-semibold text-lg">{t("app.name")}</span>
          <nav aria-label={t("nav.label")} className="flex gap-1">
            {(
              [
                ["/tournaments", "nav.tournaments"],
                ["/marathons", "nav.marathons"],
                ["/players", "nav.players"],
                ["/settings", "nav.settings"],
              ] as const
            ).map(([to, key]) => (
              <NavLink
                key={to}
                to={to}
                className={({ isActive }) =>
                  cn(
                    "rounded-md px-3 py-1.5 text-sm hover:bg-accent",
                    isActive ? "bg-accent text-accent-foreground" : "text-muted-foreground",
                  )
                }
              >
                {t(key)}
              </NavLink>
            ))}
          </nav>
        </div>
        <div className="flex items-center gap-2">
          <ThemeToggle />
          <LanguageSwitcher />
          <DataDialog />
          <AboutDialog />
        </div>
      </header>
      <main className="flex-1 px-6 py-6">
        <Outlet />
      </main>
    </div>
  );
}
