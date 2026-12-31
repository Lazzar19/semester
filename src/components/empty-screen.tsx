import type { AppRoute } from "@/lib/navigation";

type EmptyScreenProps = {
  route: AppRoute;
};

export function EmptyScreen({ route }: EmptyScreenProps) {
  const Icon = route.icon;

  return (
    <section className="flex flex-1 flex-col gap-6 p-6">
      <header className="flex flex-col gap-1">
        <h1 className="text-2xl font-medium tracking-tight">{route.title}</h1>
        <p className="text-sm text-muted-foreground">{route.description}</p>
      </header>

      <div className="flex flex-1 flex-col items-start justify-center gap-3 rounded-xl border border-dashed border-border bg-muted/30 px-6 py-12">
        <div className="flex size-10 items-center justify-center rounded-lg bg-background text-foreground ring-1 ring-border">
          <Icon className="size-5" aria-hidden="true" />
        </div>
        <h2 className="text-lg font-medium">{route.emptyTitle}</h2>
        <p className="max-w-xl text-sm leading-6 text-muted-foreground">
          {route.emptyDescription}
        </p>
      </div>
    </section>
  );
}
