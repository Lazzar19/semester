import { EmptyScreen } from "@/components/empty-screen";
import { routeByPath } from "@/lib/navigation";

type RoutePageProps = {
  path: string;
};

export function RoutePage({ path }: RoutePageProps) {
  return <EmptyScreen route={routeByPath(path)} />;
}
