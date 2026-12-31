import { useEffect, useState } from "react";
import { NavLink, Outlet, useLocation } from "react-router-dom";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarInset,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarProvider,
  SidebarRail,
  SidebarTrigger,
} from "@/components/ui/sidebar";
import { Separator } from "@/components/ui/separator";
import { getTimerSnapshot, isDesktopApp, listSubjects } from "@/lib/api";
import { timerPhaseLabel } from "@/lib/labels";
import { appRoutes } from "@/lib/navigation";
import { useUiStore } from "@/stores/ui-store";

const ollamaLabel = {
  unknown: "Ollama nije proverena",
  offline: "Ollama nije pokrenuta",
  online: "Ollama je dostupna",
} as const;

export function AppShell() {
  const location = useLocation();
  const selectedSubjectId = useUiStore((state) => state.selectedSubjectId);
  const ollamaStatus = useUiStore((state) => state.ollamaStatus);
  const timerSnapshot = useUiStore((state) => state.timerSnapshot);
  const setTimerSnapshot = useUiStore((state) => state.setTimerSnapshot);
  const [selectedSubjectName, setSelectedSubjectName] = useState<string | null>(
    null,
  );

  useEffect(() => {
    if (!isDesktopApp() || selectedSubjectId === null) {
      setSelectedSubjectName(null);
      return;
    }
    listSubjects()
      .then((subjects) => {
        const selected = subjects.find((subject) => subject.id === selectedSubjectId);
        setSelectedSubjectName(selected?.name ?? null);
      })
      .catch(() => setSelectedSubjectName(null));
  }, [selectedSubjectId, location.pathname]);

  useEffect(() => {
    if (!isDesktopApp()) return;
    getTimerSnapshot()
      .then(setTimerSnapshot)
      .catch(() => {
        // Timer status in the shell must not block navigation.
      });
  }, [location.pathname, setTimerSnapshot]);

  return (
    <SidebarProvider>
      <Sidebar collapsible="icon">
        <SidebarHeader>
          <div className="flex items-center gap-2 px-2 py-1.5">
            <div className="flex size-8 items-center justify-center rounded-lg bg-sidebar-primary text-sm font-medium text-sidebar-primary-foreground">
              S
            </div>
            <div className="flex min-w-0 flex-col group-data-[collapsible=icon]:hidden">
              <span className="truncate text-sm font-medium">Semestar</span>
              <span className="truncate text-xs text-muted-foreground">
                Studentski deo
              </span>
            </div>
          </div>
        </SidebarHeader>
        <SidebarContent>
          <SidebarGroup>
            <SidebarGroupLabel>Učenje</SidebarGroupLabel>
            <SidebarGroupContent>
              <SidebarMenu>
                {appRoutes.map((route) => {
                  const Icon = route.icon;
                  const isActive =
                    route.path === "/"
                      ? location.pathname === "/"
                      : location.pathname.startsWith(route.path);

                  return (
                    <SidebarMenuItem key={route.path}>
                      <SidebarMenuButton
                        asChild
                        isActive={isActive}
                        tooltip={route.label}
                      >
                        <NavLink to={route.path} end={route.path === "/"}>
                          <Icon />
                          <span>{route.label}</span>
                        </NavLink>
                      </SidebarMenuButton>
                    </SidebarMenuItem>
                  );
                })}
              </SidebarMenu>
            </SidebarGroupContent>
          </SidebarGroup>
        </SidebarContent>
        <SidebarFooter>
          <div className="rounded-lg px-2 py-1.5 text-xs text-muted-foreground group-data-[collapsible=icon]:hidden">
            <p>{selectedSubjectName ?? "Nijedan predmet"}</p>
            <p>
              {timerSnapshot && timerSnapshot.phase !== "idle"
                ? `${timerPhaseLabel[timerSnapshot.phase]}${
                    timerSnapshot.status === "paused" ? " · pauzirano" : ""
                  }`
                : "Tajmer nije pokrenut"}
            </p>
            <p>{ollamaLabel[ollamaStatus]}</p>
          </div>
        </SidebarFooter>
        <SidebarRail />
      </Sidebar>
      <SidebarInset>
        <header className="flex h-12 items-center gap-2 border-b px-3">
          <SidebarTrigger />
          <Separator orientation="vertical" className="h-4" />
          <p className="text-sm text-muted-foreground">
            Kalendar, plan i tajmer rade i bez Ollame.
          </p>
        </header>
        <Outlet />
      </SidebarInset>
    </SidebarProvider>
  );
}
