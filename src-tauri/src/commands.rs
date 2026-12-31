use std::sync::Mutex;

use rusqlite::Connection;
use tauri::State;

use crate::db::{self, DbResult};
use crate::models::{
    DashboardSummary, Exam, ExamInput, ReminderItem, StudyBlock, StudyPlan, StudyStats, Subject,
    SubjectInput, TimerSettings, TimerSnapshot, Topic, TopicInput,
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
    with_db(&state, |conn| {
        let topic = db::create_topic(conn, input)?;
        db::refresh_plan_if_present(conn, topic.subject_id)?;
        Ok(topic)
    })
}

#[tauri::command]
pub fn update_topic(state: State<AppState>, id: i64, input: TopicInput) -> DbResult<Topic> {
    with_db(&state, |conn| {
        let topic = db::update_topic(conn, id, input)?;
        db::refresh_plan_if_present(conn, topic.subject_id)?;
        Ok(topic)
    })
}

#[tauri::command]
pub fn delete_topic(state: State<AppState>, id: i64) -> DbResult<()> {
    with_db(&state, |conn| {
        let subject_id = db::topic_subject_id(conn, id)?;
        db::delete_topic(conn, id)?;
        db::refresh_plan_if_present(conn, subject_id)
    })
}

#[tauri::command]
pub fn list_exams(state: State<AppState>) -> DbResult<Vec<Exam>> {
    with_db(&state, db::list_exams)
}

#[tauri::command]
pub fn create_exam(state: State<AppState>, input: ExamInput) -> DbResult<Exam> {
    with_db(&state, |conn| {
        let exam = db::create_exam(conn, input)?;
        db::refresh_plan_if_present(conn, exam.subject_id)?;
        Ok(exam)
    })
}

#[tauri::command]
pub fn update_exam(state: State<AppState>, id: i64, input: ExamInput) -> DbResult<Exam> {
    with_db(&state, |conn| {
        let previous_subject = db::exam_subject_id(conn, id)?;
        let exam = db::update_exam(conn, id, input)?;
        db::refresh_plan_if_present(conn, previous_subject)?;
        if exam.subject_id != previous_subject {
            db::refresh_plan_if_present(conn, exam.subject_id)?;
        }
        Ok(exam)
    })
}

#[tauri::command]
pub fn delete_exam(state: State<AppState>, id: i64) -> DbResult<()> {
    with_db(&state, |conn| {
        let subject_id = db::exam_subject_id(conn, id)?;
        db::delete_exam(conn, id)?;
        db::refresh_plan_if_present(conn, subject_id)
    })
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

#[tauri::command]
pub fn get_daily_budget(state: State<AppState>) -> DbResult<f64> {
    with_db(&state, db::daily_budget)
}

#[tauri::command]
pub fn set_daily_budget(state: State<AppState>, hours: f64) -> DbResult<f64> {
    with_db(&state, |conn| db::set_daily_budget(conn, hours))
}

#[tauri::command]
pub fn get_study_plan(state: State<AppState>, subject_id: i64) -> DbResult<StudyPlan> {
    with_db(&state, |conn| db::get_study_plan(conn, subject_id))
}

#[tauri::command]
pub fn generate_study_plan(state: State<AppState>, subject_id: i64) -> DbResult<StudyPlan> {
    with_db(&state, |conn| db::generate_study_plan(conn, subject_id))
}

#[tauri::command]
pub fn set_study_block_done(
    state: State<AppState>,
    id: i64,
    done: bool,
) -> DbResult<StudyBlock> {
    with_db(&state, |conn| db::set_study_block_done(conn, id, done))
}

#[tauri::command]
pub fn get_timer_settings(state: State<AppState>) -> DbResult<TimerSettings> {
    with_db(&state, db::timer_settings)
}

#[tauri::command]
pub fn set_timer_settings(state: State<AppState>, settings: TimerSettings) -> DbResult<TimerSettings> {
    with_db(&state, |conn| db::set_timer_settings(conn, settings))
}

#[tauri::command]
pub fn get_timer_snapshot(state: State<AppState>) -> DbResult<TimerSnapshot> {
    with_db(&state, db::get_timer_snapshot)
}

#[tauri::command]
pub fn start_focus_session(
    state: State<AppState>,
    subject_id: i64,
    topic_id: i64,
) -> DbResult<TimerSnapshot> {
    with_db(&state, |conn| db::start_focus_session(conn, subject_id, topic_id))
}

#[tauri::command]
pub fn pause_timer(state: State<AppState>) -> DbResult<TimerSnapshot> {
    with_db(&state, db::pause_timer)
}

#[tauri::command]
pub fn resume_timer(state: State<AppState>) -> DbResult<TimerSnapshot> {
    with_db(&state, db::resume_timer)
}

#[tauri::command]
pub fn stop_timer(state: State<AppState>) -> DbResult<TimerSnapshot> {
    with_db(&state, db::stop_timer)
}

#[tauri::command]
pub fn study_stats(state: State<AppState>) -> DbResult<StudyStats> {
    with_db(&state, db::study_stats)
}
