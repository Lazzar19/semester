export type TopicStatus = "nije_poceto" | "u_toku" | "zavrseno";
export type ExamKind = "ispit" | "kolokvijum" | "projekat" | "rok";
export type StudyBlockKind = "ucenje" | "ponavljanje" | "simulacija";

export type Subject = {
  id: number;
  name: string;
  semester: string;
  notes: string;
  createdAt: string;
  updatedAt: string;
};

export type SubjectInput = {
  name: string;
  semester: string;
  notes: string;
};

export type Topic = {
  id: number;
  subjectId: number;
  title: string;
  estimatedHours: number;
  status: TopicStatus;
  createdAt: string;
  updatedAt: string;
};

export type TopicInput = {
  subjectId: number;
  title: string;
  estimatedHours: number;
  status: TopicStatus;
};

export type Exam = {
  id: number;
  subjectId: number;
  subjectName: string;
  title: string;
  kind: ExamKind;
  examDate: string;
  notes: string;
  reminderDays: number;
  createdAt: string;
  updatedAt: string;
};

export type ExamInput = {
  subjectId: number;
  title: string;
  kind: ExamKind;
  examDate: string;
  notes: string;
  reminderDays: number;
};

export type StudyBlock = {
  id: number;
  subjectId: number;
  subjectName: string;
  topicId: number | null;
  topicTitle: string | null;
  examId: number | null;
  day: string;
  durationHours: number;
  kind: StudyBlockKind;
  done: boolean;
};

export type StudyPlan = {
  subjectId: number;
  exam: Exam | null;
  blocks: StudyBlock[];
  warning: string | null;
  dailyBudget: number;
};

export type DashboardSummary = {
  nearestExam: Exam | null;
  upcomingExams: Exam[];
  todayBlocks: StudyBlock[];
  subjectCount: number;
  topicCount: number;
};

export type ReminderItem = {
  examId: number;
  title: string;
  kind: ExamKind;
  examDate: string;
  subjectName: string;
  daysUntil: number;
};

export type TimerPhase = "idle" | "focus" | "break";
export type TimerStatus = "idle" | "running" | "paused";
export type SessionStatus = "running" | "paused" | "completed" | "cancelled";

export type TimerSettings = {
  focusMinutes: number;
  breakMinutes: number;
};

export type TimerSnapshot = {
  phase: TimerPhase;
  status: TimerStatus;
  subjectId: number | null;
  topicId: number | null;
  focusMinutes: number;
  breakMinutes: number;
  elapsedSeconds: number;
  remainingSeconds: number;
  sessionId: number | null;
};

export type StudySession = {
  id: number;
  subjectId: number;
  subjectName: string;
  topicId: number | null;
  topicTitle: string | null;
  startedAt: string;
  endedAt: string | null;
  durationSeconds: number;
  focusMinutes: number;
  breakMinutes: number;
  status: SessionStatus;
};

export type SubjectStudyStat = {
  subjectId: number;
  subjectName: string;
  focusSeconds: number;
  sessionCount: number;
};

export type StudyStats = {
  todayFocusSeconds: number;
  weekFocusSeconds: number;
  sessionCount: number;
  bySubject: SubjectStudyStat[];
  recentSessions: StudySession[];
};
