use std::collections::HashMap;
use std::path::Path;

use chrono::{Duration, Local, NaiveDate, NaiveDateTime};
use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::models::{
    DashboardSummary, Exam, ExamInput, ReminderItem, StudyBlock, StudyPlan, StudySession, StudyStats,
    Subject, SubjectInput, SubjectStudyStat, TimerSettings, TimerSnapshot, Topic, TopicInput,
};
use crate::plan::{self, TopicLoad};
use crate::timer;

pub type DbResult<T> = Result<T, String>;

const TOPIC_STATUSES: [&str; 3] = ["nije_poceto", "u_toku", "zavrseno"];
const EXAM_KINDS: [&str; 4] = ["ispit", "kolokvijum", "projekat", "rok"];

pub fn open(path: &Path) -> DbResult<Connection> {
    let conn = Connection::open(path).map_err(to_string)?;
    init(&conn)?;
    Ok(conn)
}

#[cfg(test)]
pub fn open_in_memory() -> DbResult<Connection> {
    let conn = Connection::open_in_memory().map_err(to_string)?;
    init(&conn)?;
    Ok(conn)
}

fn init(conn: &Connection) -> DbResult<()> {
    conn.execute_batch(
        "
        PRAGMA foreign_keys = ON;
        CREATE TABLE IF NOT EXISTS subjects (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            semester TEXT NOT NULL DEFAULT '',
            notes TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS topics (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            subject_id INTEGER NOT NULL REFERENCES subjects(id) ON DELETE CASCADE,
            title TEXT NOT NULL,
            estimated_hours REAL NOT NULL DEFAULT 1,
            status TEXT NOT NULL DEFAULT 'nije_poceto',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS exams (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            subject_id INTEGER NOT NULL REFERENCES subjects(id) ON DELETE CASCADE,
            title TEXT NOT NULL,
            kind TEXT NOT NULL,
            exam_date TEXT NOT NULL,
            notes TEXT NOT NULL DEFAULT '',
            reminder_days INTEGER NOT NULL DEFAULT 3,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS reminder_log (
            exam_id INTEGER NOT NULL REFERENCES exams(id) ON DELETE CASCADE,
            notified_on TEXT NOT NULL,
            PRIMARY KEY (exam_id, notified_on)
        );
        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS study_blocks (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            subject_id INTEGER NOT NULL REFERENCES subjects(id) ON DELETE CASCADE,
            topic_id INTEGER REFERENCES topics(id) ON DELETE CASCADE,
            exam_id INTEGER REFERENCES exams(id) ON DELETE SET NULL,
            day TEXT NOT NULL,
            duration_hours REAL NOT NULL,
            kind TEXT NOT NULL,
            done INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS study_sessions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            subject_id INTEGER NOT NULL REFERENCES subjects(id) ON DELETE CASCADE,
            topic_id INTEGER REFERENCES topics(id) ON DELETE SET NULL,
            started_at TEXT NOT NULL,
            ended_at TEXT,
            duration_seconds INTEGER NOT NULL DEFAULT 0,
            focus_minutes INTEGER NOT NULL,
            break_minutes INTEGER NOT NULL,
            paused_seconds INTEGER NOT NULL DEFAULT 0,
            paused_at TEXT,
            status TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS timer_state (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            phase TEXT NOT NULL,
            status TEXT NOT NULL,
            session_id INTEGER REFERENCES study_sessions(id) ON DELETE SET NULL,
            subject_id INTEGER REFERENCES subjects(id) ON DELETE SET NULL,
            topic_id INTEGER REFERENCES topics(id) ON DELETE SET NULL,
            phase_started_at TEXT,
            phase_paused_at TEXT,
            phase_paused_seconds INTEGER NOT NULL DEFAULT 0,
            focus_minutes INTEGER NOT NULL,
            break_minutes INTEGER NOT NULL
        );
        ",
    )
    .map_err(to_string)?;
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('daily_study_hours', '3')",
        [],
    )
    .map_err(to_string)?;
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('focus_minutes', '25')",
        [],
    )
    .map_err(to_string)?;
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('break_minutes', '5')",
        [],
    )
    .map_err(to_string)?;
    conn.execute(
        "INSERT OR IGNORE INTO timer_state
         (id, phase, status, phase_paused_seconds, focus_minutes, break_minutes)
         VALUES (1, 'idle', 'idle', 0, 25, 5)",
        [],
    )
    .map_err(to_string)?;
    Ok(())
}

pub fn list_subjects(conn: &Connection) -> DbResult<Vec<Subject>> {
    let mut stmt = conn
        .prepare(
            "SELECT id, name, semester, notes, created_at, updated_at
             FROM subjects
             ORDER BY name COLLATE NOCASE, id",
        )
        .map_err(to_string)?;
    let rows = stmt
        .query_map([], subject_from_row)
        .map_err(to_string)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(to_string)?;
    Ok(rows)
}

pub fn create_subject(conn: &Connection, input: SubjectInput) -> DbResult<Subject> {
    let name = required_text(&input.name, "Naziv predmeta je obavezan.")?;
    let now = now_stamp();
    conn.execute(
        "INSERT INTO subjects (name, semester, notes, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![name, input.semester.trim(), input.notes.trim(), now, now],
    )
    .map_err(to_string)?;
    get_subject(conn, conn.last_insert_rowid())
}

pub fn update_subject(conn: &Connection, id: i64, input: SubjectInput) -> DbResult<Subject> {
    let name = required_text(&input.name, "Naziv predmeta je obavezan.")?;
    let changed = conn
        .execute(
            "UPDATE subjects
             SET name = ?1, semester = ?2, notes = ?3, updated_at = ?4
             WHERE id = ?5",
            params![
                name,
                input.semester.trim(),
                input.notes.trim(),
                now_stamp(),
                id
            ],
        )
        .map_err(to_string)?;
    if changed == 0 {
        return Err("Predmet nije pronađen.".into());
    }
    get_subject(conn, id)
}

pub fn delete_subject(conn: &Connection, id: i64) -> DbResult<()> {
    let changed = conn
        .execute("DELETE FROM subjects WHERE id = ?1", params![id])
        .map_err(to_string)?;
    if changed == 0 {
        return Err("Predmet nije pronađen.".into());
    }
    Ok(())
}

pub fn list_topics(conn: &Connection, subject_id: Option<i64>) -> DbResult<Vec<Topic>> {
    let mut stmt = conn
        .prepare(
            "SELECT id, subject_id, title, estimated_hours, status, created_at, updated_at
             FROM topics
             WHERE (?1 IS NULL OR subject_id = ?1)
             ORDER BY id",
        )
        .map_err(to_string)?;
    let rows = stmt
        .query_map(params![subject_id], topic_from_row)
        .map_err(to_string)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(to_string)?;
    Ok(rows)
}

pub fn create_topic(conn: &Connection, input: TopicInput) -> DbResult<Topic> {
    validate_topic(&input)?;
    ensure_subject(conn, input.subject_id)?;
    let now = now_stamp();
    conn.execute(
        "INSERT INTO topics (subject_id, title, estimated_hours, status, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            input.subject_id,
            input.title.trim(),
            input.estimated_hours,
            input.status,
            now,
            now
        ],
    )
    .map_err(to_string)?;
    get_topic(conn, conn.last_insert_rowid())
}

pub fn update_topic(conn: &Connection, id: i64, input: TopicInput) -> DbResult<Topic> {
    validate_topic(&input)?;
    ensure_subject(conn, input.subject_id)?;
    let changed = conn
        .execute(
            "UPDATE topics
             SET subject_id = ?1, title = ?2, estimated_hours = ?3, status = ?4, updated_at = ?5
             WHERE id = ?6",
            params![
                input.subject_id,
                input.title.trim(),
                input.estimated_hours,
                input.status,
                now_stamp(),
                id
            ],
        )
        .map_err(to_string)?;
    if changed == 0 {
        return Err("Tema nije pronađena.".into());
    }
    get_topic(conn, id)
}

pub fn delete_topic(conn: &Connection, id: i64) -> DbResult<()> {
    let changed = conn
        .execute("DELETE FROM topics WHERE id = ?1", params![id])
        .map_err(to_string)?;
    if changed == 0 {
        return Err("Tema nije pronađena.".into());
    }
    Ok(())
}

pub fn list_exams(conn: &Connection) -> DbResult<Vec<Exam>> {
    let mut stmt = conn
        .prepare(
            "SELECT e.id, e.subject_id, s.name, e.title, e.kind, e.exam_date, e.notes,
                    e.reminder_days, e.created_at, e.updated_at
             FROM exams e
             JOIN subjects s ON s.id = e.subject_id
             ORDER BY e.exam_date, e.id",
        )
        .map_err(to_string)?;
    let rows = stmt
        .query_map([], exam_from_row)
        .map_err(to_string)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(to_string)?;
    Ok(rows)
}

pub fn create_exam(conn: &Connection, input: ExamInput) -> DbResult<Exam> {
    validate_exam(&input)?;
    ensure_subject(conn, input.subject_id)?;
    let now = now_stamp();
    conn.execute(
        "INSERT INTO exams (subject_id, title, kind, exam_date, notes, reminder_days, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            input.subject_id,
            input.title.trim(),
            input.kind,
            input.exam_date,
            input.notes.trim(),
            input.reminder_days,
            now,
            now
        ],
    )
    .map_err(to_string)?;
    get_exam(conn, conn.last_insert_rowid())
}

pub fn update_exam(conn: &Connection, id: i64, input: ExamInput) -> DbResult<Exam> {
    validate_exam(&input)?;
    ensure_subject(conn, input.subject_id)?;
    let changed = conn
        .execute(
            "UPDATE exams
             SET subject_id = ?1, title = ?2, kind = ?3, exam_date = ?4, notes = ?5,
                 reminder_days = ?6, updated_at = ?7
             WHERE id = ?8",
            params![
                input.subject_id,
                input.title.trim(),
                input.kind,
                input.exam_date,
                input.notes.trim(),
                input.reminder_days,
                now_stamp(),
                id
            ],
        )
        .map_err(to_string)?;
    if changed == 0 {
        return Err("Događaj nije pronađen.".into());
    }
    get_exam(conn, id)
}

pub fn delete_exam(conn: &Connection, id: i64) -> DbResult<()> {
    let changed = conn
        .execute("DELETE FROM exams WHERE id = ?1", params![id])
        .map_err(to_string)?;
    if changed == 0 {
        return Err("Događaj nije pronađen.".into());
    }
    Ok(())
}

pub fn dashboard_summary(conn: &Connection) -> DbResult<DashboardSummary> {
    let today = today_iso();
    let exams = list_exams(conn)?;
    let upcoming: Vec<Exam> = exams
        .into_iter()
        .filter(|exam| exam.exam_date >= today)
        .collect();
    let subject_count = conn
        .query_row("SELECT COUNT(*) FROM subjects", [], |row| row.get(0))
        .map_err(to_string)?;
    let topic_count = conn
        .query_row("SELECT COUNT(*) FROM topics", [], |row| row.get(0))
        .map_err(to_string)?;

    Ok(DashboardSummary {
        nearest_exam: upcoming.first().cloned(),
        upcoming_exams: upcoming.into_iter().take(6).collect(),
        today_blocks: list_study_blocks_for_day(conn, &today)?,
        subject_count,
        topic_count,
    })
}

pub fn list_due_reminders(conn: &Connection) -> DbResult<Vec<ReminderItem>> {
    let today = Local::now().date_naive();
    let today_iso = today.format("%Y-%m-%d").to_string();
    let exams = list_exams(conn)?;
    let mut due = Vec::new();

    for exam in exams {
        let exam_date = parse_date(&exam.exam_date)?;
        if exam_date < today {
            continue;
        }
        let days_until = (exam_date - today).num_days();
        if days_until > exam.reminder_days {
            continue;
        }
        let already_sent: Option<i64> = conn
            .query_row(
                "SELECT 1 FROM reminder_log WHERE exam_id = ?1 AND notified_on = ?2",
                params![exam.id, today_iso],
                |row| row.get(0),
            )
            .optional()
            .map_err(to_string)?;
        if already_sent.is_some() {
            continue;
        }
        due.push(ReminderItem {
            exam_id: exam.id,
            title: exam.title,
            kind: exam.kind,
            exam_date: exam.exam_date,
            subject_name: exam.subject_name,
            days_until,
        });
    }

    Ok(due)
}

pub fn mark_reminders_sent(conn: &Connection, exam_ids: &[i64]) -> DbResult<()> {
    let today = today_iso();
    for exam_id in exam_ids {
        conn.execute(
            "INSERT OR IGNORE INTO reminder_log (exam_id, notified_on) VALUES (?1, ?2)",
            params![exam_id, today],
        )
        .map_err(to_string)?;
    }
    Ok(())
}

pub fn daily_budget(conn: &Connection) -> DbResult<f64> {
    let value: String = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'daily_study_hours'",
            [],
            |row| row.get(0),
        )
        .map_err(to_string)?;
    value
        .parse::<f64>()
        .map_err(|_| "Dnevni budžet sati nije ispravan.".into())
}

pub fn set_daily_budget(conn: &Connection, hours: f64) -> DbResult<f64> {
    if hours < 0.5 || hours > 16.0 {
        return Err("Dnevni budžet mora biti između 0.5 i 16 sati.".into());
    }
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('daily_study_hours', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![hours.to_string()],
    )
    .map_err(to_string)?;
    refresh_existing_plans(conn)?;
    daily_budget(conn)
}

pub fn list_study_blocks(conn: &Connection, subject_id: Option<i64>) -> DbResult<Vec<StudyBlock>> {
    let mut stmt = conn
        .prepare(
            "SELECT b.id, b.subject_id, s.name, b.topic_id, t.title, b.exam_id, b.day,
                    b.duration_hours, b.kind, b.done
             FROM study_blocks b
             JOIN subjects s ON s.id = b.subject_id
             LEFT JOIN topics t ON t.id = b.topic_id
             WHERE (?1 IS NULL OR b.subject_id = ?1)
             ORDER BY b.day, b.id",
        )
        .map_err(to_string)?;
    let rows = stmt
        .query_map(params![subject_id], study_block_from_row)
        .map_err(to_string)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(to_string)?;
    Ok(rows)
}

pub fn get_study_plan(conn: &Connection, subject_id: i64) -> DbResult<StudyPlan> {
    ensure_subject(conn, subject_id)?;
    let blocks = list_study_blocks(conn, Some(subject_id))?;
    Ok(StudyPlan {
        subject_id,
        exam: nearest_exam_for_subject(conn, subject_id)?,
        warning: leftover_warning(conn, subject_id, &blocks)?,
        blocks,
        daily_budget: daily_budget(conn)?,
    })
}

pub fn generate_study_plan(conn: &Connection, subject_id: i64) -> DbResult<StudyPlan> {
    ensure_subject(conn, subject_id)?;
    let exam = nearest_exam_for_subject(conn, subject_id)?
        .ok_or_else(|| "Za plan treba predstojeći ispit ili rok iz ovog predmeta.".to_string())?;
    let today = Local::now().date_naive();
    let exam_date = parse_date(&exam.exam_date)?;
    let budget = daily_budget(conn)?;
    let topics = remaining_topic_loads(conn, subject_id)?;
    let occupied = occupied_hours(conn, subject_id)?;
    let draft = plan::build_plan(today, exam_date, budget, &topics, &occupied)?;

    conn.execute(
        "DELETE FROM study_blocks WHERE subject_id = ?1 AND done = 0",
        params![subject_id],
    )
    .map_err(to_string)?;

    let now = now_stamp();
    for block in draft.blocks {
        conn.execute(
            "INSERT INTO study_blocks
             (subject_id, topic_id, exam_id, day, duration_hours, kind, done, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7)",
            params![
                subject_id,
                block.topic_id,
                exam.id,
                block.day.format("%Y-%m-%d").to_string(),
                block.duration_hours,
                block.kind,
                now
            ],
        )
        .map_err(to_string)?;
    }

    Ok(StudyPlan {
        subject_id,
        exam: Some(exam),
        blocks: list_study_blocks(conn, Some(subject_id))?,
        warning: draft.warning,
        daily_budget: budget,
    })
}

pub fn refresh_plan_if_present(conn: &Connection, subject_id: i64) -> DbResult<()> {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM study_blocks WHERE subject_id = ?1",
            params![subject_id],
            |row| row.get(0),
        )
        .map_err(to_string)?;
    if count == 0 {
        return Ok(());
    }
    match generate_study_plan(conn, subject_id) {
        Ok(_) => Ok(()),
        Err(_) => {
            conn.execute(
                "DELETE FROM study_blocks WHERE subject_id = ?1 AND done = 0",
                params![subject_id],
            )
            .map_err(to_string)?;
            Ok(())
        }
    }
}

pub fn set_study_block_done(conn: &Connection, id: i64, done: bool) -> DbResult<StudyBlock> {
    let changed = conn
        .execute(
            "UPDATE study_blocks SET done = ?1 WHERE id = ?2",
            params![if done { 1 } else { 0 }, id],
        )
        .map_err(to_string)?;
    if changed == 0 {
        return Err("Blok plana nije pronađen.".into());
    }
    get_study_block(conn, id)
}

pub fn timer_settings(conn: &Connection) -> DbResult<TimerSettings> {
    Ok(TimerSettings {
        focus_minutes: setting_i64(conn, "focus_minutes", 25)?,
        break_minutes: setting_i64(conn, "break_minutes", 5)?,
    })
}

pub fn set_timer_settings(conn: &Connection, settings: TimerSettings) -> DbResult<TimerSettings> {
    if settings.focus_minutes < 1 || settings.focus_minutes > 180 {
        return Err("Fokus mora biti između 1 i 180 minuta.".into());
    }
    if settings.break_minutes < 1 || settings.break_minutes > 60 {
        return Err("Pauza mora biti između 1 i 60 minuta.".into());
    }
    set_setting(conn, "focus_minutes", &settings.focus_minutes.to_string())?;
    set_setting(conn, "break_minutes", &settings.break_minutes.to_string())?;
    timer_settings(conn)
}

pub fn get_timer_snapshot(conn: &Connection) -> DbResult<TimerSnapshot> {
    sync_timer(conn)?;
    read_timer_snapshot(conn)
}

pub fn start_focus_session(
    conn: &Connection,
    subject_id: i64,
    topic_id: i64,
) -> DbResult<TimerSnapshot> {
    sync_timer(conn)?;
    let current = read_timer_snapshot(conn)?;
    if current.phase != "idle" {
        return Err("Tajmer je već pokrenut.".into());
    }
    ensure_subject(conn, subject_id)?;
    let topic_subject = topic_subject_id(conn, topic_id)?;
    if topic_subject != subject_id {
        return Err("Tema ne pripada izabranom predmetu.".into());
    }
    let settings = timer_settings(conn)?;
    let now = now_stamp();
    conn.execute(
        "INSERT INTO study_sessions
         (subject_id, topic_id, started_at, duration_seconds, focus_minutes, break_minutes,
          paused_seconds, status, created_at)
         VALUES (?1, ?2, ?3, 0, ?4, ?5, 0, 'running', ?3)",
        params![
            subject_id,
            topic_id,
            now,
            settings.focus_minutes,
            settings.break_minutes
        ],
    )
    .map_err(to_string)?;
    let session_id = conn.last_insert_rowid();
    conn.execute(
        "UPDATE timer_state
         SET phase = 'focus', status = 'running', session_id = ?1, subject_id = ?2, topic_id = ?3,
             phase_started_at = ?4, phase_paused_at = NULL, phase_paused_seconds = 0,
             focus_minutes = ?5, break_minutes = ?6
         WHERE id = 1",
        params![
            session_id,
            subject_id,
            topic_id,
            now,
            settings.focus_minutes,
            settings.break_minutes
        ],
    )
    .map_err(to_string)?;
    read_timer_snapshot(conn)
}

pub fn pause_timer(conn: &Connection) -> DbResult<TimerSnapshot> {
    sync_timer(conn)?;
    let current = read_timer_snapshot(conn)?;
    if current.status != "running" {
        return Err("Tajmer nije pokrenut.".into());
    }
    let now = now_stamp();
    conn.execute(
        "UPDATE timer_state SET status = 'paused', phase_paused_at = ?1 WHERE id = 1",
        params![now],
    )
    .map_err(to_string)?;
    if let Some(session_id) = current.session_id {
        conn.execute(
            "UPDATE study_sessions SET status = 'paused', paused_at = ?1 WHERE id = ?2",
            params![now, session_id],
        )
        .map_err(to_string)?;
    }
    read_timer_snapshot(conn)
}

pub fn resume_timer(conn: &Connection) -> DbResult<TimerSnapshot> {
    sync_timer(conn)?;
    let state = load_timer_state(conn)?;
    if state.status != "paused" {
        return Err("Tajmer nije pauziran.".into());
    }
    let paused_at = state
        .phase_paused_at
        .as_deref()
        .ok_or_else(|| "Nedostaje vreme pauze.".to_string())?;
    let paused_for = (now_datetime()? - parse_stamp(paused_at)?).num_seconds().max(0);
    let paused_seconds = state.phase_paused_seconds + paused_for;
    conn.execute(
        "UPDATE timer_state
         SET status = 'running', phase_paused_at = NULL, phase_paused_seconds = ?1
         WHERE id = 1",
        params![paused_seconds],
    )
    .map_err(to_string)?;
    if let Some(session_id) = state.session_id {
        conn.execute(
            "UPDATE study_sessions
             SET status = 'running', paused_at = NULL, paused_seconds = ?1
             WHERE id = ?2",
            params![paused_seconds, session_id],
        )
        .map_err(to_string)?;
    }
    read_timer_snapshot(conn)
}

pub fn stop_timer(conn: &Connection) -> DbResult<TimerSnapshot> {
    sync_timer(conn)?;
    let state = load_timer_state(conn)?;
    if state.phase == "idle" {
        return Err("Tajmer nije pokrenut.".into());
    }
    if state.phase == "focus" {
        finish_focus_session(conn, &state, false)?;
    }
    reset_timer_state(conn)?;
    read_timer_snapshot(conn)
}

pub fn study_stats(conn: &Connection) -> DbResult<StudyStats> {
    sync_timer(conn)?;
    let today = today_iso();
    let week_start = (Local::now().date_naive() - Duration::days(6))
        .format("%Y-%m-%d")
        .to_string();
    let today_focus_seconds = sum_focus_since(conn, &today)?;
    let week_focus_seconds = sum_focus_since(conn, &week_start)?;
    let session_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM study_sessions WHERE status = 'completed'",
            [],
            |row| row.get(0),
        )
        .map_err(to_string)?;

    let mut subject_stmt = conn
        .prepare(
            "SELECT s.id, s.name, COALESCE(SUM(ss.duration_seconds), 0), COUNT(ss.id)
             FROM subjects s
             LEFT JOIN study_sessions ss
               ON ss.subject_id = s.id AND ss.status = 'completed'
             GROUP BY s.id, s.name
             HAVING COUNT(ss.id) > 0
             ORDER BY SUM(ss.duration_seconds) DESC, s.name",
        )
        .map_err(to_string)?;
    let by_subject = subject_stmt
        .query_map([], |row| {
            Ok(SubjectStudyStat {
                subject_id: row.get(0)?,
                subject_name: row.get(1)?,
                focus_seconds: row.get(2)?,
                session_count: row.get(3)?,
            })
        })
        .map_err(to_string)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(to_string)?;

    Ok(StudyStats {
        today_focus_seconds,
        week_focus_seconds,
        session_count,
        by_subject,
        recent_sessions: list_recent_sessions(conn)?,
    })
}

fn sync_timer(conn: &Connection) -> DbResult<()> {
    let state = load_timer_state(conn)?;
    if state.phase == "idle" || state.status == "paused" {
        return Ok(());
    }
    let started = parse_stamp(
        state
            .phase_started_at
            .as_deref()
            .ok_or_else(|| "Nedostaje početak tajmera.".to_string())?,
    )?;
    let elapsed = timer::elapsed_seconds(started, now_datetime()?, state.phase_paused_seconds, None);
    if state.phase == "focus" && elapsed >= state.focus_minutes * 60 {
        let focus_end = timer::planned_end(started, state.phase_paused_seconds, state.focus_minutes);
        finish_focus_session(conn, &state, true)?;
        start_break_phase(conn, &format_stamp(focus_end))?;
        return sync_timer(conn);
    }
    if state.phase == "break" && elapsed >= state.break_minutes * 60 {
        reset_timer_state(conn)?;
    }
    Ok(())
}

fn finish_focus_session(conn: &Connection, state: &TimerState, planned_complete: bool) -> DbResult<()> {
    let Some(session_id) = state.session_id else {
        return Ok(());
    };
    let started = parse_stamp(
        state
            .phase_started_at
            .as_deref()
            .ok_or_else(|| "Nedostaje početak sesije.".to_string())?,
    )?;
    let paused_at = state
        .phase_paused_at
        .as_deref()
        .map(parse_stamp)
        .transpose()?;
    let elapsed = timer::elapsed_seconds(
        started,
        now_datetime()?,
        state.phase_paused_seconds,
        paused_at,
    );
    let duration = if planned_complete {
        state.focus_minutes * 60
    } else {
        timer::capped_duration(state.focus_minutes, elapsed)
    };
    let ended_at = if planned_complete {
        format_stamp(timer::planned_end(
            started,
            state.phase_paused_seconds,
            state.focus_minutes,
        ))
    } else {
        now_stamp()
    };
    if duration <= 0 {
        conn.execute(
            "UPDATE study_sessions SET status = 'cancelled', ended_at = ?1, duration_seconds = 0 WHERE id = ?2",
            params![ended_at, session_id],
        )
        .map_err(to_string)?;
        return Ok(());
    }
    conn.execute(
        "UPDATE study_sessions
         SET status = 'completed', ended_at = ?1, duration_seconds = ?2, paused_at = NULL
         WHERE id = ?3",
        params![ended_at, duration, session_id],
    )
    .map_err(to_string)?;
    Ok(())
}

fn start_break_phase(conn: &Connection, started_at: &str) -> DbResult<()> {
    conn.execute(
        "UPDATE timer_state
         SET phase = 'break', status = 'running', session_id = NULL,
             phase_started_at = ?1, phase_paused_at = NULL, phase_paused_seconds = 0
         WHERE id = 1",
        params![started_at],
    )
    .map_err(to_string)?;
    Ok(())
}

fn reset_timer_state(conn: &Connection) -> DbResult<()> {
    conn.execute(
        "UPDATE timer_state
         SET phase = 'idle', status = 'idle', session_id = NULL, subject_id = NULL, topic_id = NULL,
             phase_started_at = NULL, phase_paused_at = NULL, phase_paused_seconds = 0
         WHERE id = 1",
        [],
    )
    .map_err(to_string)?;
    Ok(())
}

fn read_timer_snapshot(conn: &Connection) -> DbResult<TimerSnapshot> {
    let state = load_timer_state(conn)?;
    if state.phase == "idle" {
        let settings = timer_settings(conn)?;
        return Ok(TimerSnapshot {
            phase: "idle".into(),
            status: "idle".into(),
            subject_id: None,
            topic_id: None,
            focus_minutes: settings.focus_minutes,
            break_minutes: settings.break_minutes,
            elapsed_seconds: 0,
            remaining_seconds: settings.focus_minutes * 60,
            session_id: None,
        });
    }
    let started = parse_stamp(
        state
            .phase_started_at
            .as_deref()
            .ok_or_else(|| "Nedostaje početak tajmera.".to_string())?,
    )?;
    let paused_at = state
        .phase_paused_at
        .as_deref()
        .map(parse_stamp)
        .transpose()?;
    let elapsed = timer::elapsed_seconds(
        started,
        now_datetime()?,
        state.phase_paused_seconds,
        paused_at,
    );
    let planned = if state.phase == "break" {
        state.break_minutes
    } else {
        state.focus_minutes
    };
    Ok(TimerSnapshot {
        phase: state.phase,
        status: state.status,
        subject_id: state.subject_id,
        topic_id: state.topic_id,
        focus_minutes: state.focus_minutes,
        break_minutes: state.break_minutes,
        elapsed_seconds: elapsed,
        remaining_seconds: timer::remaining_seconds(planned, elapsed),
        session_id: state.session_id,
    })
}

struct TimerState {
    phase: String,
    status: String,
    session_id: Option<i64>,
    subject_id: Option<i64>,
    topic_id: Option<i64>,
    phase_started_at: Option<String>,
    phase_paused_at: Option<String>,
    phase_paused_seconds: i64,
    focus_minutes: i64,
    break_minutes: i64,
}

fn load_timer_state(conn: &Connection) -> DbResult<TimerState> {
    conn.query_row(
        "SELECT phase, status, session_id, subject_id, topic_id, phase_started_at, phase_paused_at,
                phase_paused_seconds, focus_minutes, break_minutes
         FROM timer_state WHERE id = 1",
        [],
        |row| {
            Ok(TimerState {
                phase: row.get(0)?,
                status: row.get(1)?,
                session_id: row.get(2)?,
                subject_id: row.get(3)?,
                topic_id: row.get(4)?,
                phase_started_at: row.get(5)?,
                phase_paused_at: row.get(6)?,
                phase_paused_seconds: row.get(7)?,
                focus_minutes: row.get(8)?,
                break_minutes: row.get(9)?,
            })
        },
    )
    .map_err(to_string)
}

fn list_recent_sessions(conn: &Connection) -> DbResult<Vec<StudySession>> {
    let mut stmt = conn
        .prepare(
            "SELECT ss.id, ss.subject_id, s.name, ss.topic_id, t.title, ss.started_at, ss.ended_at,
                    ss.duration_seconds, ss.focus_minutes, ss.break_minutes, ss.status
             FROM study_sessions ss
             JOIN subjects s ON s.id = ss.subject_id
             LEFT JOIN topics t ON t.id = ss.topic_id
             WHERE ss.status = 'completed'
             ORDER BY ss.started_at DESC
             LIMIT 8",
        )
        .map_err(to_string)?;
    let rows = stmt
        .query_map([], |row| {
            Ok(StudySession {
                id: row.get(0)?,
                subject_id: row.get(1)?,
                subject_name: row.get(2)?,
                topic_id: row.get(3)?,
                topic_title: row.get(4)?,
                started_at: row.get(5)?,
                ended_at: row.get(6)?,
                duration_seconds: row.get(7)?,
                focus_minutes: row.get(8)?,
                break_minutes: row.get(9)?,
                status: row.get(10)?,
            })
        })
        .map_err(to_string)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(to_string)?;
    Ok(rows)
}

fn sum_focus_since(conn: &Connection, day: &str) -> DbResult<i64> {
    conn.query_row(
        "SELECT COALESCE(SUM(duration_seconds), 0) FROM study_sessions
         WHERE status = 'completed' AND substr(started_at, 1, 10) >= ?1",
        params![day],
        |row| row.get(0),
    )
    .map_err(to_string)
}

fn setting_i64(conn: &Connection, key: &str, fallback: i64) -> DbResult<i64> {
    let value: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )
        .optional()
        .map_err(to_string)?;
    Ok(value
        .and_then(|item| item.parse::<i64>().ok())
        .unwrap_or(fallback))
}

fn set_setting(conn: &Connection, key: &str, value: &str) -> DbResult<()> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )
    .map_err(to_string)?;
    Ok(())
}

fn parse_stamp(value: &str) -> DbResult<NaiveDateTime> {
    NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S")
        .map_err(|_| "Vreme sesije nije ispravno.".into())
}

fn now_datetime() -> DbResult<NaiveDateTime> {
    parse_stamp(&now_stamp())
}

fn format_stamp(value: NaiveDateTime) -> String {
    value.format("%Y-%m-%dT%H:%M:%S").to_string()
}

pub fn topic_subject_id(conn: &Connection, topic_id: i64) -> DbResult<i64> {
    conn.query_row(
        "SELECT subject_id FROM topics WHERE id = ?1",
        params![topic_id],
        |row| row.get(0),
    )
    .map_err(|_| "Tema nije pronađena.".into())
}

pub fn exam_subject_id(conn: &Connection, exam_id: i64) -> DbResult<i64> {
    conn.query_row(
        "SELECT subject_id FROM exams WHERE id = ?1",
        params![exam_id],
        |row| row.get(0),
    )
    .map_err(|_| "Događaj nije pronađen.".into())
}

fn refresh_existing_plans(conn: &Connection) -> DbResult<()> {
    let mut stmt = conn
        .prepare("SELECT DISTINCT subject_id FROM study_blocks")
        .map_err(to_string)?;
    let ids = stmt
        .query_map([], |row| row.get::<_, i64>(0))
        .map_err(to_string)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(to_string)?;
    for subject_id in ids {
        refresh_plan_if_present(conn, subject_id)?;
    }
    Ok(())
}

fn list_study_blocks_for_day(conn: &Connection, day: &str) -> DbResult<Vec<StudyBlock>> {
    let mut stmt = conn
        .prepare(
            "SELECT b.id, b.subject_id, s.name, b.topic_id, t.title, b.exam_id, b.day,
                    b.duration_hours, b.kind, b.done
             FROM study_blocks b
             JOIN subjects s ON s.id = b.subject_id
             LEFT JOIN topics t ON t.id = b.topic_id
             WHERE b.day = ?1
             ORDER BY b.id",
        )
        .map_err(to_string)?;
    let rows = stmt
        .query_map(params![day], study_block_from_row)
        .map_err(to_string)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(to_string)?;
    Ok(rows)
}

fn leftover_warning(
    conn: &Connection,
    subject_id: i64,
    blocks: &[StudyBlock],
) -> DbResult<Option<String>> {
    let remaining: f64 = remaining_topic_loads(conn, subject_id)?
        .iter()
        .map(|topic| topic.remaining_hours)
        .sum();
    let scheduled: f64 = blocks
        .iter()
        .filter(|block| !block.done && block.kind == "ucenje")
        .map(|block| block.duration_hours)
        .sum();
    let leftover = remaining - scheduled;
    if leftover > 0.001 {
        Ok(Some(format!(
            "Do roka ne staje ceo preostali obim. Ostaje još {:.1} h. Povećaj dnevni budžet ili pomeri rok.",
            leftover
        )))
    } else {
        Ok(None)
    }
}

fn nearest_exam_for_subject(conn: &Connection, subject_id: i64) -> DbResult<Option<Exam>> {
    let today = today_iso();
    Ok(list_exams(conn)?
        .into_iter()
        .find(|exam| exam.subject_id == subject_id && exam.exam_date >= today))
}

fn remaining_topic_loads(conn: &Connection, subject_id: i64) -> DbResult<Vec<TopicLoad>> {
    let topics = list_topics(conn, Some(subject_id))?;
    let mut loads = Vec::new();
    for topic in topics {
        if topic.status == "zavrseno" {
            continue;
        }
        let done_hours: f64 = conn
            .query_row(
                "SELECT COALESCE(SUM(duration_hours), 0) FROM study_blocks
                 WHERE topic_id = ?1 AND done = 1",
                params![topic.id],
                |row| row.get(0),
            )
            .map_err(to_string)?;
        let remaining = (topic.estimated_hours - done_hours).max(0.0);
        if remaining > 0.0 {
            loads.push(TopicLoad {
                id: topic.id,
                remaining_hours: remaining,
            });
        }
    }
    Ok(loads)
}

fn occupied_hours(conn: &Connection, subject_id: i64) -> DbResult<HashMap<NaiveDate, f64>> {
    let mut occupied = HashMap::new();
    let blocks = list_study_blocks(conn, None)?;
    for block in blocks {
        if block.subject_id == subject_id && !block.done {
            continue;
        }
        let day = parse_date(&block.day)?;
        *occupied.entry(day).or_insert(0.0) += block.duration_hours;
    }
    Ok(occupied)
}

fn get_study_block(conn: &Connection, id: i64) -> DbResult<StudyBlock> {
    conn.query_row(
        "SELECT b.id, b.subject_id, s.name, b.topic_id, t.title, b.exam_id, b.day,
                b.duration_hours, b.kind, b.done
         FROM study_blocks b
         JOIN subjects s ON s.id = b.subject_id
         LEFT JOIN topics t ON t.id = b.topic_id
         WHERE b.id = ?1",
        params![id],
        study_block_from_row,
    )
    .map_err(|_| "Blok plana nije pronađen.".into())
}

fn study_block_from_row(row: &Row<'_>) -> rusqlite::Result<StudyBlock> {
    let done: i64 = row.get(9)?;
    Ok(StudyBlock {
        id: row.get(0)?,
        subject_id: row.get(1)?,
        subject_name: row.get(2)?,
        topic_id: row.get(3)?,
        topic_title: row.get(4)?,
        exam_id: row.get(5)?,
        day: row.get(6)?,
        duration_hours: row.get(7)?,
        kind: row.get(8)?,
        done: done != 0,
    })
}

fn get_subject(conn: &Connection, id: i64) -> DbResult<Subject> {
    conn.query_row(
        "SELECT id, name, semester, notes, created_at, updated_at FROM subjects WHERE id = ?1",
        params![id],
        subject_from_row,
    )
    .map_err(|_| "Predmet nije pronađen.".into())
}

fn get_topic(conn: &Connection, id: i64) -> DbResult<Topic> {
    conn.query_row(
        "SELECT id, subject_id, title, estimated_hours, status, created_at, updated_at
         FROM topics WHERE id = ?1",
        params![id],
        topic_from_row,
    )
    .map_err(|_| "Tema nije pronađena.".into())
}

fn get_exam(conn: &Connection, id: i64) -> DbResult<Exam> {
    conn.query_row(
        "SELECT e.id, e.subject_id, s.name, e.title, e.kind, e.exam_date, e.notes,
                e.reminder_days, e.created_at, e.updated_at
         FROM exams e
         JOIN subjects s ON s.id = e.subject_id
         WHERE e.id = ?1",
        params![id],
        exam_from_row,
    )
    .map_err(|_| "Događaj nije pronađen.".into())
}

fn ensure_subject(conn: &Connection, id: i64) -> DbResult<()> {
    let exists: Option<i64> = conn
        .query_row("SELECT id FROM subjects WHERE id = ?1", params![id], |row| {
            row.get(0)
        })
        .optional()
        .map_err(to_string)?;
    if exists.is_none() {
        return Err("Predmet nije pronađen.".into());
    }
    Ok(())
}

fn validate_topic(input: &TopicInput) -> DbResult<()> {
    required_text(&input.title, "Naziv teme je obavezan.")?;
    if input.estimated_hours <= 0.0 {
        return Err("Procena obima mora biti veća od nule.".into());
    }
    if !TOPIC_STATUSES.contains(&input.status.as_str()) {
        return Err("Status teme nije ispravan.".into());
    }
    Ok(())
}

fn validate_exam(input: &ExamInput) -> DbResult<()> {
    required_text(&input.title, "Naziv događaja je obavezan.")?;
    parse_date(&input.exam_date)?;
    if !EXAM_KINDS.contains(&input.kind.as_str()) {
        return Err("Vrsta događaja nije ispravna.".into());
    }
    if input.reminder_days < 0 || input.reminder_days > 30 {
        return Err("Podsetnik mora biti između 0 i 30 dana.".into());
    }
    Ok(())
}

fn required_text(value: &str, message: &str) -> DbResult<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(message.into());
    }
    Ok(trimmed.to_string())
}

fn parse_date(value: &str) -> DbResult<NaiveDate> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").map_err(|_| "Datum nije ispravan.".into())
}

fn today_iso() -> String {
    Local::now().date_naive().format("%Y-%m-%d").to_string()
}

fn now_stamp() -> String {
    Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

fn subject_from_row(row: &Row<'_>) -> rusqlite::Result<Subject> {
    Ok(Subject {
        id: row.get(0)?,
        name: row.get(1)?,
        semester: row.get(2)?,
        notes: row.get(3)?,
        created_at: row.get(4)?,
        updated_at: row.get(5)?,
    })
}

fn topic_from_row(row: &Row<'_>) -> rusqlite::Result<Topic> {
    Ok(Topic {
        id: row.get(0)?,
        subject_id: row.get(1)?,
        title: row.get(2)?,
        estimated_hours: row.get(3)?,
        status: row.get(4)?,
        created_at: row.get(5)?,
        updated_at: row.get(6)?,
    })
}

fn exam_from_row(row: &Row<'_>) -> rusqlite::Result<Exam> {
    Ok(Exam {
        id: row.get(0)?,
        subject_id: row.get(1)?,
        subject_name: row.get(2)?,
        title: row.get(3)?,
        kind: row.get(4)?,
        exam_date: row.get(5)?,
        notes: row.get(6)?,
        reminder_days: row.get(7)?,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
    })
}

fn to_string(error: impl ToString) -> String {
    error.to_string()
}

#[cfg(test)]
mod tests {
    use chrono::Duration;

    use super::*;

    fn sample_subject() -> SubjectInput {
        SubjectInput {
            name: "  Matematika  ".into(),
            semester: "3".into(),
            notes: "Analiza".into(),
        }
    }

    #[test]
    fn subject_crud_survives_roundtrip() {
        let conn = open_in_memory().unwrap();
        let created = create_subject(&conn, sample_subject()).unwrap();
        assert_eq!(created.name, "Matematika");

        let updated = update_subject(
            &conn,
            created.id,
            SubjectInput {
                name: "Matematika 1".into(),
                semester: "3".into(),
                notes: "".into(),
            },
        )
        .unwrap();
        assert_eq!(updated.name, "Matematika 1");
        assert_eq!(list_subjects(&conn).unwrap().len(), 1);

        delete_subject(&conn, created.id).unwrap();
        assert!(list_subjects(&conn).unwrap().is_empty());
    }

    #[test]
    fn topics_and_exams_cascade_with_subject() {
        let conn = open_in_memory().unwrap();
        let subject = create_subject(&conn, sample_subject()).unwrap();
        create_topic(
            &conn,
            TopicInput {
                subject_id: subject.id,
                title: "Limes".into(),
                estimated_hours: 3.0,
                status: "nije_poceto".into(),
            },
        )
        .unwrap();
        create_exam(
            &conn,
            ExamInput {
                subject_id: subject.id,
                title: "Kolokvijum 1".into(),
                kind: "kolokvijum".into(),
                exam_date: "2026-12-31".into(),
                notes: "".into(),
                reminder_days: 3,
            },
        )
        .unwrap();

        delete_subject(&conn, subject.id).unwrap();
        assert!(list_topics(&conn, None).unwrap().is_empty());
        assert!(list_exams(&conn).unwrap().is_empty());
    }

    #[test]
    fn dashboard_picks_nearest_upcoming_exam() {
        let conn = open_in_memory().unwrap();
        let subject = create_subject(&conn, sample_subject()).unwrap();
        let today = Local::now().date_naive();
        let later = (today + Duration::days(10)).format("%Y-%m-%d").to_string();
        let sooner = (today + Duration::days(2)).format("%Y-%m-%d").to_string();
        let past = (today - Duration::days(2)).format("%Y-%m-%d").to_string();

        for (title, date) in [("Kasnije", later), ("Uskoro", sooner), ("Proslo", past)] {
            create_exam(
                &conn,
                ExamInput {
                    subject_id: subject.id,
                    title: title.into(),
                    kind: "ispit".into(),
                    exam_date: date,
                    notes: "".into(),
                    reminder_days: 3,
                },
            )
            .unwrap();
        }

        let summary = dashboard_summary(&conn).unwrap();
        assert_eq!(summary.nearest_exam.unwrap().title, "Uskoro");
        assert_eq!(summary.upcoming_exams.len(), 2);
    }

    #[test]
    fn reminder_is_listed_once_per_day() {
        let conn = open_in_memory().unwrap();
        let subject = create_subject(&conn, sample_subject()).unwrap();
        let exam_date = (Local::now().date_naive() + Duration::days(1))
            .format("%Y-%m-%d")
            .to_string();
        let exam = create_exam(
            &conn,
            ExamInput {
                subject_id: subject.id,
                title: "Rok".into(),
                kind: "rok".into(),
                exam_date,
                notes: "".into(),
                reminder_days: 3,
            },
        )
        .unwrap();

        let due = list_due_reminders(&conn).unwrap();
        assert_eq!(due.len(), 1);
        mark_reminders_sent(&conn, &[exam.id]).unwrap();
        assert!(list_due_reminders(&conn).unwrap().is_empty());
    }

    #[test]
    fn data_survives_reopen() {
        let dir = std::env::temp_dir().join(format!(
            "semestar-persist-{}-{}",
            std::process::id(),
            Local::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("semestar.db");

        {
            let conn = open(&path).unwrap();
            let subject = create_subject(&conn, sample_subject()).unwrap();
            create_topic(
                &conn,
                TopicInput {
                    subject_id: subject.id,
                    title: "Limes".into(),
                    estimated_hours: 2.0,
                    status: "u_toku".into(),
                },
            )
            .unwrap();
            create_exam(
                &conn,
                ExamInput {
                    subject_id: subject.id,
                    title: "Ispit".into(),
                    kind: "ispit".into(),
                    exam_date: "2027-01-15".into(),
                    notes: "".into(),
                    reminder_days: 3,
                },
            )
            .unwrap();
        }

        let conn = open(&path).unwrap();
        assert_eq!(list_subjects(&conn).unwrap()[0].name, "Matematika");
        assert_eq!(list_topics(&conn, None).unwrap()[0].title, "Limes");
        assert_eq!(list_exams(&conn).unwrap()[0].title, "Ispit");

        drop(conn);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn plan_changes_when_exam_date_changes() {
        let conn = open_in_memory().unwrap();
        let subject = create_subject(&conn, sample_subject()).unwrap();
        create_topic(
            &conn,
            TopicInput {
                subject_id: subject.id,
                title: "Limes".into(),
                estimated_hours: 4.0,
                status: "nije_poceto".into(),
            },
        )
        .unwrap();
        let first_date = (Local::now().date_naive() + Duration::days(10))
            .format("%Y-%m-%d")
            .to_string();
        let exam = create_exam(
            &conn,
            ExamInput {
                subject_id: subject.id,
                title: "Ispit".into(),
                kind: "ispit".into(),
                exam_date: first_date,
                notes: "".into(),
                reminder_days: 3,
            },
        )
        .unwrap();

        let first_plan = generate_study_plan(&conn, subject.id).unwrap();
        assert!(!first_plan.blocks.is_empty());
        let first_last_day = first_plan.blocks.last().unwrap().day.clone();

        let later_date = (Local::now().date_naive() + Duration::days(16))
            .format("%Y-%m-%d")
            .to_string();
        update_exam(
            &conn,
            exam.id,
            ExamInput {
                subject_id: subject.id,
                title: "Ispit".into(),
                kind: "ispit".into(),
                exam_date: later_date,
                notes: "".into(),
                reminder_days: 3,
            },
        )
        .unwrap();
        refresh_plan_if_present(&conn, subject.id).unwrap();

        let second_plan = get_study_plan(&conn, subject.id).unwrap();
        let second_last_day = second_plan.blocks.last().unwrap().day.clone();
        assert_ne!(first_last_day, second_last_day);
    }

    fn sample_topic(subject_id: i64) -> TopicInput {
        TopicInput {
            subject_id,
            title: "Limes".into(),
            estimated_hours: 2.0,
            status: "u_toku".into(),
        }
    }

    fn backdate_running_timer(conn: &Connection, minutes: i64) {
        let past = (Local::now() - Duration::minutes(minutes))
            .format("%Y-%m-%dT%H:%M:%S")
            .to_string();
        conn.execute(
            "UPDATE timer_state SET phase_started_at = ?1 WHERE id = 1",
            params![past],
        )
        .unwrap();
        conn.execute(
            "UPDATE study_sessions SET started_at = ?1 WHERE status IN ('running', 'paused')",
            params![past],
        )
        .unwrap();
    }

    #[test]
    fn running_session_survives_reopen() {
        let dir = std::env::temp_dir().join(format!(
            "semestar-timer-{}-{}",
            std::process::id(),
            Local::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("semestar.db");

        let session_id;
        {
            let conn = open(&path).unwrap();
            let subject = create_subject(&conn, sample_subject()).unwrap();
            let topic = create_topic(&conn, sample_topic(subject.id)).unwrap();
            let snapshot = start_focus_session(&conn, subject.id, topic.id).unwrap();
            session_id = snapshot.session_id.unwrap();
            assert_eq!(snapshot.phase, "focus");
            assert_eq!(snapshot.status, "running");
        }

        let conn = open(&path).unwrap();
        let snapshot = get_timer_snapshot(&conn).unwrap();
        assert_eq!(snapshot.phase, "focus");
        assert_eq!(snapshot.status, "running");
        assert_eq!(snapshot.session_id, Some(session_id));
        assert!(snapshot.elapsed_seconds >= 0);
        assert!(snapshot.remaining_seconds <= 25 * 60);

        drop(conn);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn downtime_completes_focus_and_break_from_the_clock() {
        let conn = open_in_memory().unwrap();
        let subject = create_subject(&conn, sample_subject()).unwrap();
        let topic = create_topic(&conn, sample_topic(subject.id)).unwrap();
        start_focus_session(&conn, subject.id, topic.id).unwrap();
        backdate_running_timer(&conn, 40);

        let snapshot = get_timer_snapshot(&conn).unwrap();
        assert_eq!(snapshot.phase, "idle");
        assert_eq!(snapshot.status, "idle");

        let stats = study_stats(&conn).unwrap();
        assert_eq!(stats.session_count, 1);
        assert_eq!(stats.recent_sessions[0].duration_seconds, 25 * 60);
        assert_eq!(stats.today_focus_seconds, 25 * 60);
    }

    #[test]
    fn downtime_starts_break_from_planned_focus_end() {
        let conn = open_in_memory().unwrap();
        let subject = create_subject(&conn, sample_subject()).unwrap();
        let topic = create_topic(&conn, sample_topic(subject.id)).unwrap();
        start_focus_session(&conn, subject.id, topic.id).unwrap();
        backdate_running_timer(&conn, 27);

        let snapshot = get_timer_snapshot(&conn).unwrap();
        assert_eq!(snapshot.phase, "break");
        assert_eq!(snapshot.status, "running");
        assert!(snapshot.elapsed_seconds >= 110);
        assert!(snapshot.elapsed_seconds <= 130);
        assert_eq!(study_stats(&conn).unwrap().recent_sessions[0].duration_seconds, 25 * 60);
    }

    #[test]
    fn early_stop_records_elapsed_focus_time() {
        let conn = open_in_memory().unwrap();
        let subject = create_subject(&conn, sample_subject()).unwrap();
        let topic = create_topic(&conn, sample_topic(subject.id)).unwrap();
        start_focus_session(&conn, subject.id, topic.id).unwrap();
        backdate_running_timer(&conn, 2);

        let snapshot = stop_timer(&conn).unwrap();
        assert_eq!(snapshot.phase, "idle");
        let stats = study_stats(&conn).unwrap();
        assert_eq!(stats.session_count, 1);
        assert!(stats.recent_sessions[0].duration_seconds >= 110);
        assert!(stats.recent_sessions[0].duration_seconds <= 130);
    }

    #[test]
    fn paused_session_keeps_elapsed_time() {
        let conn = open_in_memory().unwrap();
        let subject = create_subject(&conn, sample_subject()).unwrap();
        let topic = create_topic(&conn, sample_topic(subject.id)).unwrap();
        start_focus_session(&conn, subject.id, topic.id).unwrap();
        backdate_running_timer(&conn, 3);
        let paused = pause_timer(&conn).unwrap();
        assert_eq!(paused.status, "paused");
        let elapsed = paused.elapsed_seconds;
        assert!(elapsed >= 170);

        let still_paused = get_timer_snapshot(&conn).unwrap();
        assert_eq!(still_paused.status, "paused");
        assert_eq!(still_paused.elapsed_seconds, elapsed);

        let resumed = resume_timer(&conn).unwrap();
        assert_eq!(resumed.status, "running");
        assert!(resumed.elapsed_seconds >= elapsed);
    }
}
