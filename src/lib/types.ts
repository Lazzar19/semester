export type TopicStatus = "nije_poceto" | "u_toku" | "zavrseno";
export type ExamKind = "ispit" | "kolokvijum" | "projekat" | "rok";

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

export type DashboardSummary = {
  nearestExam: Exam | null;
  upcomingExams: Exam[];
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
