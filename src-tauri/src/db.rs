use std::path::Path;

use chrono::{Local, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::models::{
    DashboardSummary, Exam, ExamInput, ReminderItem, Subject, SubjectInput, Topic, TopicInput,
};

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
        ",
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
}
