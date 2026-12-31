use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Subject {
    pub id: i64,
    pub name: String,
    pub semester: String,
    pub notes: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubjectInput {
    pub name: String,
    pub semester: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Topic {
    pub id: i64,
    pub subject_id: i64,
    pub title: String,
    pub estimated_hours: f64,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicInput {
    pub subject_id: i64,
    pub title: String,
    pub estimated_hours: f64,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Exam {
    pub id: i64,
    pub subject_id: i64,
    pub subject_name: String,
    pub title: String,
    pub kind: String,
    pub exam_date: String,
    pub notes: String,
    pub reminder_days: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExamInput {
    pub subject_id: i64,
    pub title: String,
    pub kind: String,
    pub exam_date: String,
    pub notes: String,
    pub reminder_days: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardSummary {
    pub nearest_exam: Option<Exam>,
    pub upcoming_exams: Vec<Exam>,
    pub today_blocks: Vec<StudyBlock>,
    pub subject_count: i64,
    pub topic_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StudyBlock {
    pub id: i64,
    pub subject_id: i64,
    pub subject_name: String,
    pub topic_id: Option<i64>,
    pub topic_title: Option<String>,
    pub exam_id: Option<i64>,
    pub day: String,
    pub duration_hours: f64,
    pub kind: String,
    pub done: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StudyPlan {
    pub subject_id: i64,
    pub exam: Option<Exam>,
    pub blocks: Vec<StudyBlock>,
    pub warning: Option<String>,
    pub daily_budget: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderItem {
    pub exam_id: i64,
    pub title: String,
    pub kind: String,
    pub exam_date: String,
    pub subject_name: String,
    pub days_until: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimerSettings {
    pub focus_minutes: i64,
    pub break_minutes: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StudySession {
    pub id: i64,
    pub subject_id: i64,
    pub subject_name: String,
    pub topic_id: Option<i64>,
    pub topic_title: Option<String>,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub duration_seconds: i64,
    pub focus_minutes: i64,
    pub break_minutes: i64,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimerSnapshot {
    pub phase: String,
    pub status: String,
    pub subject_id: Option<i64>,
    pub topic_id: Option<i64>,
    pub focus_minutes: i64,
    pub break_minutes: i64,
    pub elapsed_seconds: i64,
    pub remaining_seconds: i64,
    pub session_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubjectStudyStat {
    pub subject_id: i64,
    pub subject_name: String,
    pub focus_seconds: i64,
    pub session_count: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StudyStats {
    pub today_focus_seconds: i64,
    pub week_focus_seconds: i64,
    pub session_count: i64,
    pub by_subject: Vec<SubjectStudyStat>,
    pub recent_sessions: Vec<StudySession>,
}
