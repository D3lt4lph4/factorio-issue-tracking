//! The rocket silo at the end of a line: one rocket per iteration, carrying the work items the line released during the iteration's dates.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use factory_domain::work_item::WorkItem;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Silo {
    /// The rocket of the iteration whose dates contain today; `None` when no known iteration does.
    pub loading: Option<Rocket>,
    /// What the loading rocket carries; empty without one.
    pub loading_items: Vec<RocketItem>,
    /// The rockets of the iterations that ended, the most recent first.
    pub launched: Vec<Rocket>,
    /// Every work item the line ever closed, in a rocket or not.
    pub total: u32,
}

/// One iteration and how many work items the line released during its dates.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Rocket {
    /// The iteration's title; empty when it has none.
    pub title: String,
    #[ts(type = "string")]
    pub start_date: NaiveDate,
    #[ts(type = "string")]
    pub due_date: NaiveDate,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct RocketItem {
    #[ts(type = "number")]
    pub work_item_id: i64,
    #[ts(type = "number")]
    pub iid: i64,
    pub project_path: String,
    pub title: String,
    pub web_url: String,
    pub assignees: Vec<String>,
    #[ts(type = "string")]
    pub closed_at: DateTime<Utc>,
}

/// The silo of one line.
///
/// `work_items` are all the synced work items: the iterations they are planned in are the rockets, one per distinct
/// iteration having both dates and started by `today`. `released` are the closed items whose last step was on this line; each goes into
/// the rocket whose dates (both included, in UTC) contain the day it was closed, whatever iteration it was planned in.
pub fn silo(work_items: &[WorkItem], released: &[&WorkItem], today: NaiveDate) -> Silo {
    // Keyed by (start, due), so ordered by date; the first title met for those dates is kept.
    let mut iterations: BTreeMap<(NaiveDate, NaiveDate), &str> = BTreeMap::new();
    for iteration in work_items.iter().filter_map(|item| item.iteration.as_ref()) {
        if let (Some(start), Some(due)) = (iteration.start_date, iteration.due_date)
            && start <= today
        {
            iterations.entry((start, due)).or_insert(&iteration.title);
        }
    }
    let closed_within = |start: NaiveDate, due: NaiveDate| {
        released.iter().copied().filter(move |item| {
            item.closed_at
                .is_some_and(|closed_at| (start..=due).contains(&closed_at.date_naive()))
        })
    };

    let mut silo = Silo {
        loading: None,
        loading_items: vec![],
        launched: vec![],
        total: released.len() as u32,
    };
    for ((start, due), title) in iterations.into_iter().rev() {
        let rocket = Rocket {
            title: title.to_string(),
            start_date: start,
            due_date: due,
            count: closed_within(start, due).count() as u32,
        };
        if due < today {
            silo.launched.push(rocket);
        } else if silo.loading.is_none() {
            silo.loading_items = closed_within(start, due).map(rocket_item).collect();
            // The most recently closed first.
            silo.loading_items
                .sort_by_key(|item| (std::cmp::Reverse(item.closed_at), item.work_item_id));
            silo.loading = Some(rocket);
        }
    }
    silo
}

fn rocket_item(item: &WorkItem) -> RocketItem {
    RocketItem {
        work_item_id: item.id,
        iid: item.iid,
        project_path: item.project_path.clone(),
        title: item.title.clone(),
        web_url: item.web_url.clone(),
        assignees: item.assignees.clone(),
        // Only closed items are released.
        closed_at: item.closed_at.unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::work_item;
    use chrono::TimeZone;
    use factory_domain::iteration::Iteration;

    fn day(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    /// Three iterations of four weeks that follow each other, as GitLab makes them: no title.
    fn october() -> Iteration {
        iteration("", day(2026, 10, 25), day(2026, 11, 21))
    }

    fn december() -> Iteration {
        iteration("", day(2026, 11, 22), day(2026, 12, 19))
    }

    fn january() -> Iteration {
        iteration("", day(2026, 12, 20), day(2027, 1, 16))
    }

    fn iteration(title: &str, start: NaiveDate, due: NaiveDate) -> Iteration {
        Iteration {
            title: title.to_string(),
            start_date: Some(start),
            due_date: Some(due),
        }
    }

    fn planned_in(id: i64, iteration: Iteration) -> WorkItem {
        let mut item = work_item(id, &["dev::doing"]);
        item.iteration = Some(iteration);
        item
    }

    /// A work item of no iteration, closed at that hour (UTC) of that day.
    fn closed_on(id: i64, date: NaiveDate, hour: u32) -> WorkItem {
        let mut item = work_item(id, &["dev::go-prod"]);
        item.state = "closed".to_string();
        item.closed_at = Some(Utc.from_utc_datetime(&date.and_hms_opt(hour, 0, 0).unwrap()));
        item
    }

    /// A day of the December iteration.
    fn today() -> NaiveDate {
        day(2026, 12, 14)
    }

    fn windows(rockets: &[Rocket]) -> Vec<(NaiveDate, NaiveDate)> {
        rockets
            .iter()
            .map(|rocket| (rocket.start_date, rocket.due_date))
            .collect()
    }

    // A rocket is one iteration.

    #[test]
    fn the_iteration_containing_today_is_loading_and_the_ended_ones_are_launched_most_recent_first()
    {
        let september = iteration("", day(2026, 9, 27), day(2026, 10, 24));
        let items = [
            planned_in(1, september),
            planned_in(2, december()),
            planned_in(3, october()),
        ];
        let silo = silo(&items, &[], today());
        let loading = silo.loading.unwrap();
        assert_eq!(
            (loading.start_date, loading.due_date),
            (day(2026, 11, 22), day(2026, 12, 19))
        );
        assert_eq!(
            windows(&silo.launched),
            vec![
                (day(2026, 10, 25), day(2026, 11, 21)),
                (day(2026, 9, 27), day(2026, 10, 24))
            ]
        );
    }

    #[test]
    fn an_iteration_that_has_not_started_is_no_rocket() {
        let items = [planned_in(1, december()), planned_in(2, january())];
        let silo = silo(&items, &[], today());
        assert_eq!(silo.loading.unwrap().due_date, day(2026, 12, 19));
        assert!(silo.launched.is_empty());
    }

    #[test]
    fn an_iteration_carried_by_many_work_items_is_one_rocket() {
        let items = [
            planned_in(1, october()),
            planned_in(2, october()),
            planned_in(3, october()),
            planned_in(4, december()),
            planned_in(5, december()),
        ];
        let silo = silo(&items, &[], today());
        assert!(silo.loading.is_some());
        assert_eq!(silo.launched.len(), 1);
    }

    #[test]
    fn the_title_of_the_iteration_is_the_title_of_the_rocket_and_stays_empty_without_one() {
        let items = [
            planned_in(
                1,
                iteration("Sprint 12", day(2026, 11, 22), day(2026, 12, 19)),
            ),
            planned_in(2, october()),
        ];
        let silo = silo(&items, &[], today());
        assert_eq!(silo.loading.unwrap().title, "Sprint 12");
        assert_eq!(silo.launched[0].title, "");
    }

    #[test]
    fn without_any_iteration_there_is_no_rocket() {
        let shipped = closed_on(1, day(2026, 12, 2), 10);
        let silo = silo(std::slice::from_ref(&shipped), &[&shipped], today());
        assert_eq!(
            silo,
            Silo {
                loading: None,
                loading_items: vec![],
                launched: vec![],
                total: 1,
            }
        );
    }

    // A rocket carries what the line released during its dates.

    #[test]
    fn an_item_closed_during_the_current_iteration_is_in_the_loading_rocket() {
        let shipped = closed_on(7, day(2026, 12, 2), 10);
        let items = [planned_in(1, december()), planned_in(2, october())];
        let silo = silo(&items, &[&shipped], today());
        assert_eq!(silo.loading.unwrap().count, 1);
        assert_eq!(silo.launched[0].count, 0);
        assert_eq!(
            silo.loading_items,
            vec![RocketItem {
                work_item_id: 7,
                iid: 7,
                project_path: "group/project".to_string(),
                title: "Item 7".to_string(),
                web_url: "https://gitlab.example/group/project/-/issues/7".to_string(),
                assignees: vec![],
                closed_at: shipped.closed_at.unwrap(),
            }]
        );
    }

    #[test]
    fn an_item_planned_in_an_earlier_iteration_is_in_the_rocket_of_the_day_it_was_closed() {
        let mut late = closed_on(7, day(2026, 12, 2), 10);
        late.iteration = Some(october());
        let items = [planned_in(1, december()), late.clone()];
        let silo = silo(&items, &[&late], today());
        assert_eq!(silo.loading.unwrap().count, 1);
        assert_eq!(silo.launched[0].count, 0);
    }

    #[test]
    fn an_item_closed_during_an_ended_iteration_is_in_that_launched_rocket_and_not_listed() {
        let shipped = closed_on(7, day(2026, 11, 3), 10);
        let items = [planned_in(1, december()), planned_in(2, october())];
        let silo = silo(&items, &[&shipped], today());
        assert_eq!(silo.launched[0].count, 1);
        assert_eq!(silo.loading.unwrap().count, 0);
        assert!(silo.loading_items.is_empty());
    }

    #[test]
    fn the_last_day_of_an_iteration_is_in_its_rocket_and_the_next_day_in_the_next() {
        let last_evening = closed_on(7, day(2026, 12, 19), 23);
        let next_morning = closed_on(8, day(2026, 12, 20), 0);
        let items = [planned_in(1, december()), planned_in(2, january())];
        let silo = silo(&items, &[&last_evening, &next_morning], day(2027, 1, 14));
        assert_eq!(silo.launched[0].count, 1);
        assert_eq!(silo.loading.unwrap().count, 1);
        assert_eq!(silo.loading_items[0].work_item_id, 8);
    }

    #[test]
    fn an_item_closed_before_the_oldest_iteration_is_in_no_rocket() {
        let old = closed_on(7, day(2026, 9, 1), 10);
        let items = [planned_in(1, december()), planned_in(2, october())];
        let silo = silo(&items, &[&old], today());
        assert_eq!(silo.loading.unwrap().count, 0);
        assert_eq!(silo.launched[0].count, 0);
        assert!(silo.loading_items.is_empty());
    }
}
