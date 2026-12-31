import { invoke, isTauri } from "@tauri-apps/api/core";
import type {
  DashboardSummary,
  Exam,
  ExamInput,
  ReminderItem,
  StudyBlock,
  StudyPlan,
  StudyStats,
  Subject,
  SubjectInput,
  TimerSettings,
  TimerSnapshot,
  Topic,
  TopicInput,
} from "@/lib/types";

export function isDesktopApp(): boolean {
  return isTauri();
}

function desktopOnly(): never {
  throw new Error(
    "Podaci se čuvaju u Windows aplikaciji. Pokreni je komandom npm run tauri dev.",
  );
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!isDesktopApp()) {
    desktopOnly();
  }
  return invoke<T>(command, args);
}

export function listSubjects() {
  return call<Subject[]>("list_subjects");
}

export function createSubject(input: SubjectInput) {
  return call<Subject>("create_subject", { input });
}

export function updateSubject(id: number, input: SubjectInput) {
  return call<Subject>("update_subject", { id, input });
}

export function deleteSubject(id: number) {
  return call<void>("delete_subject", { id });
}

export function listTopics(subjectId?: number) {
  return call<Topic[]>("list_topics", { subjectId: subjectId ?? null });
}

export function createTopic(input: TopicInput) {
  return call<Topic>("create_topic", { input });
}

export function updateTopic(id: number, input: TopicInput) {
  return call<Topic>("update_topic", { id, input });
}

export function deleteTopic(id: number) {
  return call<void>("delete_topic", { id });
}

export function listExams() {
  return call<Exam[]>("list_exams");
}

export function createExam(input: ExamInput) {
  return call<Exam>("create_exam", { input });
}

export function updateExam(id: number, input: ExamInput) {
  return call<Exam>("update_exam", { id, input });
}

export function deleteExam(id: number) {
  return call<void>("delete_exam", { id });
}

export function getDashboardSummary() {
  return call<DashboardSummary>("dashboard_summary");
}

export function listDueReminders() {
  return call<ReminderItem[]>("list_due_reminders");
}

export function markRemindersSent(examIds: number[]) {
  return call<void>("mark_reminders_sent", { examIds });
}

export function getDailyBudget() {
  return call<number>("get_daily_budget");
}

export function setDailyBudget(hours: number) {
  return call<number>("set_daily_budget", { hours });
}

export function getStudyPlan(subjectId: number) {
  return call<StudyPlan>("get_study_plan", { subjectId });
}

export function generateStudyPlan(subjectId: number) {
  return call<StudyPlan>("generate_study_plan", { subjectId });
}

export function setStudyBlockDone(id: number, done: boolean) {
  return call<StudyBlock>("set_study_block_done", { id, done });
}

export function getTimerSettings() {
  return call<TimerSettings>("get_timer_settings");
}

export function setTimerSettings(settings: TimerSettings) {
  return call<TimerSettings>("set_timer_settings", { settings });
}

export function getTimerSnapshot() {
  return call<TimerSnapshot>("get_timer_snapshot");
}

export function startFocusSession(subjectId: number, topicId: number) {
  return call<TimerSnapshot>("start_focus_session", { subjectId, topicId });
}

export function pauseTimer() {
  return call<TimerSnapshot>("pause_timer");
}

export function resumeTimer() {
  return call<TimerSnapshot>("resume_timer");
}

export function stopTimer() {
  return call<TimerSnapshot>("stop_timer");
}

export function getStudyStats() {
  return call<StudyStats>("study_stats");
}

export function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return "Došlo je do greške.";
}
