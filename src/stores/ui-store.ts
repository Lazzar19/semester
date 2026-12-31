import { create } from "zustand";

export type OllamaStatus = "unknown" | "offline" | "online";

type UiState = {
  selectedSubjectId: string | null;
  ollamaStatus: OllamaStatus;
  timerRunning: boolean;
  setSelectedSubjectId: (id: string | null) => void;
};

export const useUiStore = create<UiState>((set) => ({
  selectedSubjectId: null,
  ollamaStatus: "unknown",
  timerRunning: false,
  setSelectedSubjectId: (id) => set({ selectedSubjectId: id }),
}));
