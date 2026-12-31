import { create } from "zustand";
import type { TimerSnapshot } from "@/lib/types";

export type OllamaStatus = "unknown" | "offline" | "online";

type UiState = {
  selectedSubjectId: number | null;
  ollamaStatus: OllamaStatus;
  timerSnapshot: TimerSnapshot | null;
  setSelectedSubjectId: (id: number | null) => void;
  setTimerSnapshot: (snapshot: TimerSnapshot | null) => void;
};

export const useUiStore = create<UiState>((set) => ({
  selectedSubjectId: null,
  ollamaStatus: "unknown",
  timerSnapshot: null,
  setSelectedSubjectId: (id) => set({ selectedSubjectId: id }),
  setTimerSnapshot: (snapshot) => set({ timerSnapshot: snapshot }),
}));
