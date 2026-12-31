import type { LucideIcon } from "lucide-react";
import {
  BookOpen,
  CalendarDays,
  ClipboardList,
  GraduationCap,
  History,
  House,
  Timer,
} from "lucide-react";

export type AppRoute = {
  path: string;
  label: string;
  title: string;
  description: string;
  emptyTitle: string;
  emptyDescription: string;
  icon: LucideIcon;
};

export const appRoutes: AppRoute[] = [
  {
    path: "/",
    label: "Početna",
    title: "Početna",
    description: "Najbliži rok i današnji plan biće ovde.",
    emptyTitle: "Još nema pregleda",
    emptyDescription:
      "Kad uneseš predmete i rokove, ovde će stajati najbliži ispit i današnji plan učenja.",
    icon: House,
  },
  {
    path: "/predmeti",
    label: "Predmeti",
    title: "Predmeti",
    description: "Predmeti, semestar i teme.",
    emptyTitle: "Nema predmeta",
    emptyDescription:
      "Unos, izmena i brisanje predmeta dolaze u sledećoj fazi. Podaci će ostajati na disku.",
    icon: GraduationCap,
  },
  {
    path: "/kalendar",
    label: "Kalendar",
    title: "Kalendar",
    description: "Ispiti, kolokvijumi, projekti i rokovi.",
    emptyTitle: "Kalendar je prazan",
    emptyDescription:
      "Ovde ćeš unositi ispite i kolokvijume. Podsetnik će biti Windows notifikacija.",
    icon: CalendarDays,
  },
  {
    path: "/plan",
    label: "Plan učenja",
    title: "Plan učenja",
    description: "Raspored tema do ispita, bez AI-ja.",
    emptyTitle: "Plan još nije napravljen",
    emptyDescription:
      "Plan će nastajati iz tema, datuma ispita i dnevnog budžeta sati. Model sme samo da objasni već izračunat plan.",
    icon: ClipboardList,
  },
  {
    path: "/tajmer",
    label: "Tajmer",
    title: "Fokus tajmer",
    description: "Sesija vezana za predmet i temu.",
    emptyTitle: "Tajmer nije pokrenut",
    emptyDescription:
      "Podrazumevano 25/5, uz izmenu trajanja. Trajanje će se računati iz sata, pa rad u pozadini neće kvariti merenje.",
    icon: Timer,
  },
  {
    path: "/skripta",
    label: "Skripta",
    title: "Skripta i pitanja",
    description: "Pitanja nad uvezenom skriptom, sa izvorom.",
    emptyTitle: "Nema uvezene skripte",
    emptyDescription:
      "Uvoz PDF-a ili nalepljenog teksta dolazi kasnije. Odgovor će nositi dokument i stranu, ili jasno reći da toga nema u skripti.",
    icon: BookOpen,
  },
  {
    path: "/rokovi",
    label: "Prethodni rokovi",
    title: "Prethodni rokovi",
    description: "Pitanja sa starih rokova i teme koje se ponavljaju.",
    emptyTitle: "Nema unetih rokova",
    emptyDescription:
      "Pitanja unosiš ti. Pregled će pokazati šta se ponavlja i šta plan još ne pokriva.",
    icon: History,
  },
  {
    path: "/simulacija",
    label: "Simulacija",
    title: "Simulacija ispita",
    description: "Lokalna provera znanja iz skripte i starih rokova.",
    emptyTitle: "Simulacija nije spremna",
    emptyDescription:
      "Biće višestruki izbor, tačno/netačno i kratak odgovor. Rezultat će se čuvati i uticati na plan.",
    icon: ClipboardList,
  },
];

export function routeByPath(path: string): AppRoute {
  return appRoutes.find((route) => route.path === path) ?? appRoutes[0];
}
