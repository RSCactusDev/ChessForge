import { cn } from "cn";
import { ChartColumn, Flag, type LucideIcon, Settings, Trophy, Users } from "lucide-react";
import { useTranslation } from "react-i18next";
import { NavLink, Outlet } from "react-router";
import appIcon from "@/assets/app-icon.png";
import { AboutDialog } from "@/features/settings/components/AboutDialog";
import { DataDialog } from "@/features/settings/components/DataDialog";
import { LanguageSwitcher } from "@/features/settings/components/LanguageSwitcher";
import { ThemeToggle } from "@/features/settings/components/ThemeToggle";
import { useMenuLayout } from "@/features/settings/queries";

const NAV: readonly (readonly [string, string, LucideIcon])[] = [
  ["/tournaments", "nav.tournaments", Trophy],
  ["/marathons", "nav.marathons", Flag],
  ["/players", "nav.players", Users],
  ["/statistics", "nav.statistics", ChartColumn],
  ["/settings", "nav.settings", Settings],
];

/** The app frame: the main menu across the top, or down the left (a setting). */
export function MainLayout() {
  const { data: layout = "verticalIcons" } = useMenuLayout();
  if (layout === "vertical") return <VerticalLayout />;
  if (layout === "verticalIcons") return <IconsLayout />;
  return <HorizontalLayout />;
}

function HorizontalLayout() {
  const { t } = useTranslation();
  return (
    <div className="flex min-h-screen flex-col">
      <header className="flex items-center justify-between border-b px-6 py-3">
        <div className="flex items-center gap-6">
          <span className="font-semibold text-lg">{t("app.name")}</span>
          <nav aria-label={t("nav.label")} className="flex gap-1">
            {NAV.map(([to, key]) => (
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
        <Tools />
      </header>
      <main className="flex-1 px-6 py-6">
        <Outlet />
      </main>
    </div>
  );
}

function VerticalLayout() {
  const { t } = useTranslation();
  return (
    <div className="flex min-h-screen">
      <aside className="sticky top-0 flex h-screen w-52 shrink-0 flex-col gap-4 border-r px-3 py-4">
        <span className="px-3 font-semibold text-lg">{t("app.name")}</span>
        <nav aria-label={t("nav.label")} className="flex flex-col gap-1">
          {NAV.map(([to, key, Icon]) => (
            <NavLink
              key={to}
              to={to}
              className={({ isActive }) =>
                cn(
                  "flex items-center gap-2 rounded-md px-3 py-2 text-sm hover:bg-accent",
                  isActive
                    ? "bg-accent font-medium text-accent-foreground"
                    : "text-muted-foreground",
                )
              }
            >
              <Icon className="size-4" />
              {t(key)}
            </NavLink>
          ))}
        </nav>
        <div className="mt-auto px-1">
          <Tools />
        </div>
      </aside>
      <main className="min-w-0 flex-1 px-6 py-6">
        <Outlet />
      </main>
    </div>
  );
}

/** A narrow sidebar: the app icon, then the menu as icons (names on hover). */
function IconsLayout() {
  const { t } = useTranslation();
  return (
    <div className="flex min-h-screen">
      <aside className="sticky top-0 flex h-screen w-20 shrink-0 flex-col items-center gap-4 border-r py-4">
        <img src={appIcon} alt={t("app.name")} title={t("app.name")} width={44} height={44} />
        <nav aria-label={t("nav.label")} className="flex flex-col items-center gap-1">
          {NAV.map(([to, key, Icon]) => (
            <NavLink
              key={to}
              to={to}
              title={t(key)}
              aria-label={t(key)}
              className={({ isActive }) =>
                cn(
                  "flex size-11 items-center justify-center rounded-md hover:bg-accent",
                  isActive ? "bg-accent text-accent-foreground" : "text-muted-foreground",
                )
              }
            >
              <Icon className="size-5" />
            </NavLink>
          ))}
        </nav>
        <div className="mt-auto">
          <Tools stacked />
        </div>
      </aside>
      <main className="min-w-0 flex-1 px-6 py-6">
        <Outlet />
      </main>
    </div>
  );
}

/** Theme, language, data and About (one under another in the narrow sidebar). */
function Tools({ stacked = false }: { stacked?: boolean }) {
  return (
    <div
      className={stacked ? "flex flex-col items-center gap-2" : "flex flex-wrap items-center gap-2"}
    >
      <ThemeToggle />
      <LanguageSwitcher compact={stacked} />
      <DataDialog />
      <AboutDialog />
    </div>
  );
}
