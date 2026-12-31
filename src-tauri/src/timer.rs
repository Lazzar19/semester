use chrono::{Duration, NaiveDateTime};

pub fn elapsed_seconds(
    started_at: NaiveDateTime,
    now: NaiveDateTime,
    paused_seconds: i64,
    paused_at: Option<NaiveDateTime>,
) -> i64 {
    let end = paused_at.unwrap_or(now);
    (end - started_at).num_seconds().saturating_sub(paused_seconds).max(0)
}

pub fn remaining_seconds(planned_minutes: i64, elapsed: i64) -> i64 {
    (planned_minutes * 60 - elapsed).max(0)
}

pub fn capped_duration(planned_minutes: i64, elapsed: i64) -> i64 {
    elapsed.min(planned_minutes * 60).max(0)
}

pub fn planned_end(
    started_at: NaiveDateTime,
    paused_seconds: i64,
    planned_minutes: i64,
) -> NaiveDateTime {
    started_at + Duration::seconds(paused_seconds.max(0) + planned_minutes.max(0) * 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stamp(value: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S").unwrap()
    }

    #[test]
    fn elapsed_uses_clock_not_tick_count() {
        let elapsed = elapsed_seconds(
            stamp("2026-01-01T10:00:00"),
            stamp("2026-01-01T10:07:30"),
            0,
            None,
        );
        assert_eq!(elapsed, 450);
    }

    #[test]
    fn pause_freezes_elapsed_time() {
        let elapsed = elapsed_seconds(
            stamp("2026-01-01T10:00:00"),
            stamp("2026-01-01T10:20:00"),
            0,
            Some(stamp("2026-01-01T10:05:00")),
        );
        assert_eq!(elapsed, 300);
    }

    #[test]
    fn completed_duration_does_not_exceed_planned_focus() {
        assert_eq!(capped_duration(25, 3_600), 1_500);
        assert_eq!(remaining_seconds(25, 1_500), 0);
    }

    #[test]
    fn planned_end_includes_paused_time() {
        let end = planned_end(stamp("2026-01-01T10:00:00"), 600, 25);
        assert_eq!(end, stamp("2026-01-01T10:35:00"));
    }
}
