use std::collections::HashMap;

use chrono::{Duration, NaiveDate};

#[derive(Debug, Clone)]
pub struct TopicLoad {
    pub id: i64,
    pub remaining_hours: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlannedBlock {
    pub topic_id: Option<i64>,
    pub day: NaiveDate,
    pub duration_hours: f64,
    pub kind: String,
}

#[derive(Debug, Clone)]
pub struct PlanDraft {
    pub blocks: Vec<PlannedBlock>,
    pub warning: Option<String>,
}

pub fn build_plan(
    today: NaiveDate,
    exam_date: NaiveDate,
    daily_budget: f64,
    topics: &[TopicLoad],
    occupied: &HashMap<NaiveDate, f64>,
) -> Result<PlanDraft, String> {
    if daily_budget <= 0.0 {
        return Err("Dnevni budžet sati mora biti veći od nule.".into());
    }
    if exam_date <= today {
        return Err("Plan se pravi samo za rok koji još nije stigao.".into());
    }

    let days_until = (exam_date - today).num_days();
    let reserve_review = days_until >= 3;
    let study_end = if reserve_review {
        exam_date - Duration::days(3)
    } else {
        exam_date - Duration::days(1)
    };

    let mut queue: Vec<TopicLoad> = topics
        .iter()
        .filter(|topic| topic.remaining_hours > 0.0)
        .cloned()
        .collect();
    let mut blocks = Vec::new();
    let mut day = today;

    while day <= study_end {
        let mut capacity = remaining_capacity(day, daily_budget, occupied);
        while capacity > 0.001 {
            let Some(topic) = queue.first_mut() else {
                break;
            };
            let hours = topic.remaining_hours.min(capacity);
            if hours <= 0.001 {
                queue.remove(0);
                continue;
            }
            blocks.push(PlannedBlock {
                topic_id: Some(topic.id),
                day,
                duration_hours: round_hours(hours),
                kind: "ucenje".into(),
            });
            topic.remaining_hours -= hours;
            capacity -= hours;
            if topic.remaining_hours <= 0.001 {
                queue.remove(0);
            }
        }
        day += Duration::days(1);
    }

    if reserve_review {
        push_fixed_block(
            &mut blocks,
            exam_date - Duration::days(2),
            daily_budget,
            occupied,
            "ponavljanje",
        );
        push_fixed_block(
            &mut blocks,
            exam_date - Duration::days(1),
            daily_budget,
            occupied,
            "simulacija",
        );
    }

    let leftover: f64 = queue.iter().map(|topic| topic.remaining_hours).sum();
    let warning = if leftover > 0.001 {
        Some(format!(
            "Do roka ne staje ceo preostali obim. Ostaje još {:.1} h. Povećaj dnevni budžet ili pomeri rok.",
            leftover
        ))
    } else {
        None
    };

    Ok(PlanDraft { blocks, warning })
}

fn push_fixed_block(
    blocks: &mut Vec<PlannedBlock>,
    day: NaiveDate,
    daily_budget: f64,
    occupied: &HashMap<NaiveDate, f64>,
    kind: &str,
) {
    let capacity = remaining_capacity(day, daily_budget, occupied);
    if capacity <= 0.001 {
        return;
    }
    blocks.push(PlannedBlock {
        topic_id: None,
        day,
        duration_hours: round_hours(capacity),
        kind: kind.into(),
    });
}

fn remaining_capacity(
    day: NaiveDate,
    daily_budget: f64,
    occupied: &HashMap<NaiveDate, f64>,
) -> f64 {
    (daily_budget - occupied.get(&day).copied().unwrap_or(0.0)).max(0.0)
}

fn round_hours(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(value: &str) -> NaiveDate {
        NaiveDate::parse_from_str(value, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn reserves_last_two_days_when_there_is_enough_time() {
        let draft = build_plan(
            day("2026-01-01"),
            day("2026-01-08"),
            3.0,
            &[TopicLoad {
                id: 1,
                remaining_hours: 4.0,
            }],
            &HashMap::new(),
        )
        .unwrap();

        assert!(draft
            .blocks
            .iter()
            .any(|block| block.kind == "ponavljanje" && block.day == day("2026-01-06")));
        assert!(draft
            .blocks
            .iter()
            .any(|block| block.kind == "simulacija" && block.day == day("2026-01-07")));
        assert!(draft
            .blocks
            .iter()
            .filter(|block| block.kind == "ucenje")
            .all(|block| block.day <= day("2026-01-05")));
        assert!(draft.warning.is_none());
    }

    #[test]
    fn skips_review_days_when_the_exam_is_too_close() {
        let draft = build_plan(
            day("2026-01-01"),
            day("2026-01-03"),
            3.0,
            &[TopicLoad {
                id: 1,
                remaining_hours: 2.0,
            }],
            &HashMap::new(),
        )
        .unwrap();

        assert!(draft.blocks.iter().all(|block| block.kind == "ucenje"));
        assert!(draft.blocks.iter().all(|block| block.day < day("2026-01-03")));
    }

    #[test]
    fn respects_daily_budget_and_other_subjects() {
        let mut occupied = HashMap::new();
        occupied.insert(day("2026-01-01"), 2.0);

        let draft = build_plan(
            day("2026-01-01"),
            day("2026-01-06"),
            3.0,
            &[TopicLoad {
                id: 1,
                remaining_hours: 3.0,
            }],
            &occupied,
        )
        .unwrap();

        let first_day: f64 = draft
            .blocks
            .iter()
            .filter(|block| block.day == day("2026-01-01") && block.kind == "ucenje")
            .map(|block| block.duration_hours)
            .sum();
        assert!(first_day <= 1.0 + 0.001);
    }

    #[test]
    fn warns_when_remaining_hours_do_not_fit() {
        let draft = build_plan(
            day("2026-01-01"),
            day("2026-01-03"),
            1.0,
            &[TopicLoad {
                id: 1,
                remaining_hours: 5.0,
            }],
            &HashMap::new(),
        )
        .unwrap();

        assert!(draft.warning.is_some());
    }
}
