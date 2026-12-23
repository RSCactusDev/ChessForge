import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { createHashRouter, Navigate, RouterProvider } from "react-router";
import { useHighlightColor, useLanguage, useTheme } from "@/features/settings/queries";
import { MainLayout } from "@/layouts/MainLayout";
import { errorMessage } from "@/lib/errors";
import { LocalRatingsPage } from "@/pages/LocalRatingsPage";
import { LocalRatingsPrintPage } from "@/pages/LocalRatingsPrintPage";
import { MarathonPage } from "@/pages/MarathonPage";
import { MarathonPrintPage } from "@/pages/MarathonPrintPage";
import { MarathonsPage } from "@/pages/MarathonsPage";
import { PlayersPage } from "@/pages/PlayersPage";
import { PrintPage } from "@/pages/PrintPage";
import { RatingsPage } from "@/pages/RatingsPage";
import { RoundPage } from "@/pages/RoundPage";
import { SettingsPage } from "@/pages/SettingsPage";
import { StandingsPage } from "@/pages/StandingsPage";
import { StatisticsPage } from "@/pages/StatisticsPage";
import { TournamentPage } from "@/pages/TournamentPage";
import { TournamentsPage } from "@/pages/TournamentsPage";

const queryClient = new QueryClient({
  defaultOptions: {
    // Local Tauri commands: no network, so no retries or refetch-on-focus.
    queries: { retry: false, refetchOnWindowFocus: false },
  },
});

// Hash routing: the app is served from Tauri's custom protocol, not a web server.
const router = createHashRouter([
  {
    element: <MainLayout />,
    children: [
      { index: true, element: <Navigate to="/tournaments" replace /> },
      { path: "tournaments", element: <TournamentsPage /> },
      { path: "tournaments/:id", element: <TournamentPage /> },
      { path: "tournaments/:id/rounds/:number", element: <RoundPage /> },
      { path: "tournaments/:id/standings", element: <StandingsPage /> },
      { path: "tournaments/:id/ratings", element: <RatingsPage /> },
      { path: "marathons", element: <MarathonsPage /> },
      { path: "marathons/:id", element: <MarathonPage /> },
      { path: "players", element: <PlayersPage /> },
      { path: "local-ratings", element: <LocalRatingsPage /> },
      { path: "statistics", element: <StatisticsPage /> },
      { path: "settings", element: <SettingsPage /> },
    ],
  },
  // Printouts: outside the app layout, so only the sheet is printed.
  { path: "print/tournaments/:id/:kind", element: <PrintPage /> },
  { path: "print/marathons/:id", element: <MarathonPrintPage /> },
  { path: "print/local-ratings", element: <LocalRatingsPrintPage /> },
]);

/**
 * Waits for the saved language and theme before showing the app, so it never
 * flashes in the wrong language or colors.
 */
function LanguageGate() {
  const { t } = useTranslation();
  const language = useLanguage();
  const theme = useTheme();
  const highlight = useHighlightColor();

  if (language.isPending || theme.isPending || highlight.isPending) {
    return <p className="p-6 text-muted-foreground">{t("app.loading")}</p>;
  }
  const error = language.error ?? theme.error ?? highlight.error;
  if (error) {
    return (
      <p role="alert" className="p-6 text-destructive">
        {errorMessage(t, error)}
      </p>
    );
  }
  return <RouterProvider router={router} />;
}

export function App() {
  return (
    <QueryClientProvider client={queryClient}>
      <LanguageGate />
    </QueryClientProvider>
  );
}
