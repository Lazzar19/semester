use std::sync::Mutex;

use rusqlite::Connection;
use tauri::State;

use crate::db::{self, DbResult};
use crate::models::{
    DashboardSummary, Exam, ExamInput, ReminderItem, Subject, SubjectInput, Topic, TopicInput,
};

pub struct AppState {
    pub db: Mutex<Connection>,
}

fn with_db<T>(state: &State<AppState>, f: impl FnOnce(&Connection) -> DbResult<T>) -> DbResult<T> {
    let conn = state
        .db
        .lock()
        .map_err(|_| "Baza trenutno nije dostupna.".to_string())?;
    f(&conn)
}

#[tauri::command]
pub fn list_subjects(state: State<AppState>) -> DbResult<Vec<Subject>> {
    with_db(&state, db::list_subjects)
}

#[tauri::command]
pub fn create_subject(state: State<AppState>, input: SubjectInput) -> DbResult<Subject> {
    with_db(&state, |conn| db::create_subject(conn, input))
}

#[tauri::command]
pub fn update_subject(state: State<AppState>, id: i64, input: SubjectInput) -> DbResult<Subject> {
    with_db(&state, |conn| db::update_subject(conn, id, input))
}

#[tauri::command]
pub fn delete_subject(state: State<AppState>, id: i64) -> DbResult<()> {
    with_db(&state, |conn| db::delete_subject(conn, id))
}

#[tauri::command]
pub fn list_topics(state: State<AppState>, subject_id: Option<i64>) -> DbResult<Vec<Topic>> {
    with_db(&state, |conn| db::list_topics(conn, subject_id))
}

#[tauri::command]
pub fn create_topic(state: State<AppState>, input: TopicInput) -> DbResult<Topic> {
    with_db(&state, |conn| db::create_topic(conn, input))
}

#[tauri::command]
pub fn update_topic(state: State<AppState>, id: i64, input: TopicInput) -> DbResult<Topic> {
    with_db(&state, |conn| db::update_topic(conn, id, input))
}

#[tauri::command]
pub fn delete_topic(state: State<AppState>, id: i64) -> DbResult<()> {
    with_db(&state, |conn| db::delete_topic(conn, id))
}

#[tauri::command]
pub fn list_exams(state: State<AppState>) -> DbResult<Vec<Exam>> {
    with_db(&state, db::list_exams)
}

#[tauri::command]
pub fn create_exam(state: State<AppState>, input: ExamInput) -> DbResult<Exam> {
    with_db(&state, |conn| db::create_exam(conn, input))
}

#[tauri::command]
pub fn update_exam(state: State<AppState>, id: i64, input: ExamInput) -> DbResult<Exam> {
    with_db(&state, |conn| db::update_exam(conn, id, input))
}

#[tauri::command]
pub fn delete_exam(state: State<AppState>, id: i64) -> DbResult<()> {
    with_db(&state, |conn| db::delete_exam(conn, id))
}

#[tauri::command]
pub fn dashboard_summary(state: State<AppState>) -> DbResult<DashboardSummary> {
    with_db(&state, db::dashboard_summary)
}

#[tauri::command]
pub fn list_due_reminders(state: State<AppState>) -> DbResult<Vec<ReminderItem>> {
    with_db(&state, db::list_due_reminders)
}

#[tauri::command]
pub fn mark_reminders_sent(state: State<AppState>, exam_ids: Vec<i64>) -> DbResult<()> {
    with_db(&state, |conn| db::mark_reminders_sent(conn, &exam_ids))
}
