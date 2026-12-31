import { useEffect } from "react";
import { BrowserRouter, Navigate, Route, Routes } from "react-router-dom";
import { AppShell } from "@/components/app-shell";
import { TooltipProvider } from "@/components/ui/tooltip";
import { isDesktopApp } from "@/lib/api";
import { appRoutes } from "@/lib/navigation";
import { notifyDueReminders } from "@/lib/reminders";
import { RoutePage } from "@/pages/route-page";

function App() {
  useEffect(() => {
    if (!isDesktopApp()) return;
    notifyDueReminders().catch(() => {
      // Reminders must not block calendar, plan, or the rest of the app.
    });
  }, []);

  return (
    <TooltipProvider>
      <BrowserRouter>
        <Routes>
          <Route element={<AppShell />}>
            {appRoutes.map((route) => (
              <Route
                key={route.path}
                path={route.path}
                element={<RoutePage path={route.path} />}
              />
            ))}
            <Route path="*" element={<Navigate to="/" replace />} />
          </Route>
        </Routes>
      </BrowserRouter>
    </TooltipProvider>
  );
}

export default App;
