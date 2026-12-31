import { EmptyScreen } from "@/components/empty-screen";
import { routeByPath } from "@/lib/navigation";
import { CalendarPage } from "@/pages/calendar-page";
import { HomePage } from "@/pages/home-page";
import { PlanPage } from "@/pages/plan-page";
import { SubjectsPage } from "@/pages/subjects-page";
import { TimerPage } from "@/pages/timer-page";

type RoutePageProps = {
  path: string;
};

export function RoutePage({ path }: RoutePageProps) {
  if (path === "/") return <HomePage />;
  if (path === "/predmeti") return <SubjectsPage />;
  if (path === "/kalendar") return <CalendarPage />;
  if (path === "/plan") return <PlanPage />;
  if (path === "/tajmer") return <TimerPage />;
  return <EmptyScreen route={routeByPath(path)} />;
}
