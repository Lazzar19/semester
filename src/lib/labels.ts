import type { ExamKind, StudyBlockKind, TimerPhase, TopicStatus } from "@/lib/types";

export const topicStatusLabel: Record<TopicStatus, string> = {
  nije_poceto: "Nije početo",
  u_toku: "U toku",
  zavrseno: "Završeno",
};

export const examKindLabel: Record<ExamKind, string> = {
  ispit: "Ispit",
  kolokvijum: "Kolokvijum",
  projekat: "Projekat",
  rok: "Rok",
};

export const studyBlockKindLabel: Record<StudyBlockKind, string> = {
  ucenje: "Učenje",
  ponavljanje: "Ponavljanje",
  simulacija: "Simulacija",
};

export const timerPhaseLabel: Record<TimerPhase, string> = {
  idle: "Spreman",
  focus: "Fokus",
  break: "Pauza",
};

export const topicStatuses = Object.keys(topicStatusLabel) as TopicStatus[];
export const examKinds = Object.keys(examKindLabel) as ExamKind[];
