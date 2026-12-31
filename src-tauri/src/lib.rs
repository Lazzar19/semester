mod commands;
mod db;
mod models;
mod plan;
mod timer;

use std::fs;
use std::sync::Mutex;

use tauri::Manager;

use crate::commands::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            fs::create_dir_all(&dir)?;
            let conn = db::open(&dir.join("semestar.db")).map_err(std::io::Error::other)?;
            app.manage(AppState {
                db: Mutex::new(conn),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_subjects,
            commands::create_subject,
            commands::update_subject,
            commands::delete_subject,
            commands::list_topics,
            commands::create_topic,
            commands::update_topic,
            commands::delete_topic,
            commands::list_exams,
            commands::create_exam,
            commands::update_exam,
            commands::delete_exam,
            commands::dashboard_summary,
            commands::list_due_reminders,
            commands::mark_reminders_sent,
            commands::get_daily_budget,
            commands::set_daily_budget,
            commands::get_study_plan,
            commands::generate_study_plan,
            commands::set_study_block_done,
            commands::get_timer_settings,
            commands::set_timer_settings,
            commands::get_timer_snapshot,
            commands::start_focus_session,
            commands::pause_timer,
            commands::resume_timer,
            commands::stop_timer,
            commands::study_stats
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
