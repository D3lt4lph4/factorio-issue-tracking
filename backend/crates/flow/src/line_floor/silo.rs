//! The silo of a line: one rocket per iteration, carrying the work items closed during its dates whose last step was on the line.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use factory_domain::work_item::WorkItem;
use serde::Serialize;
use ts_rs::TS;

use crate::positioned_factory::PositionedFactory;

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Silo {
    /// The rocket of the iteration whose dates contain today; `None` when no known iteration does.
    pub loading_rocket: Option<Rocket>,
    /// What the loading rocket carries; empty without one.
    pub loading_rocket_items: Vec<RocketItem>,
    /// The rockets of the iterations that ended, the most recent first.
    pub launched_rockets: Vec<Rocket>,
    /// Every work item the line ever closed, in a rocket or not.
    pub closed_work_item_count: u32,
}

/// One iteration and how many work items were closed during its dates after a last step on the line.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Rocket {
    /// The iteration's title; empty when it has none.
    pub title: String,
    #[ts(type = "string")]
    pub start_date: NaiveDate,
    #[ts(type = "string")]
    pub due_date: NaiveDate,
    pub work_item_count: u32,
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

/// An iteration whose two dates are known and that started by today.
struct StartedIteration<'a> {
    title: &'a str,
    start_date: NaiveDate,
    due_date: NaiveDate,
}

/// The silo of one line.
pub fn silo(positioned_factory: &PositionedFactory, line_index: usize) -> Silo {
    let today = positioned_factory.snapshot_period.now.date_naive();
    let positioned_work_items = &positioned_factory.positioned_work_items;
    let work_items = positioned_work_items
        .iter()
        .map(|positioned_work_item| positioned_work_item.work_item_with_history.work_item);
    let work_items_closed_on_line: Vec<&WorkItem> = positioned_work_items
        .iter()
        .filter(|positioned_work_item| {
            positioned_work_item.closed_on_line_index == Some(line_index)
        })
        .map(|positioned_work_item| positioned_work_item.work_item_with_history.work_item)
        .collect();
    silo_of(
        &started_iterations(work_items, today),
        &work_items_closed_on_line,
        today,
    )
}

/// `started_iterations`: the most recent first. `closed_work_items`: those whose last step was on the line.
fn silo_of(
    started_iterations: &[StartedIteration],
    closed_work_items: &[&WorkItem],
    today: NaiveDate,
) -> Silo {
    let current_iteration = started_iterations
        .iter()
        .find(|started_iteration| started_iteration.due_date >= today);
    Silo {
        loading_rocket: current_iteration
            .map(|started_iteration| rocket_of(started_iteration, closed_work_items)),
        loading_rocket_items: current_iteration.map_or(vec![], |started_iteration| {
            rocket_items(started_iteration, closed_work_items)
        }),
        launched_rockets: started_iterations
            .iter()
            .filter(|started_iteration| started_iteration.due_date < today)
            .map(|started_iteration| rocket_of(started_iteration, closed_work_items))
            .collect(),
        closed_work_item_count: closed_work_items.len() as u32,
    }
}

/// The distinct iterations the work items are planned in, the most recent first.
fn started_iterations<'a>(
    work_items: impl Iterator<Item = &'a WorkItem>,
    today: NaiveDate,
) -> Vec<StartedIteration<'a>> {
    // Ordered by start date, then due date; the first title met for those dates is kept.
    let mut titles_by_dates: BTreeMap<(NaiveDate, NaiveDate), &str> = BTreeMap::new();
    for iteration in work_items.filter_map(|work_item| work_item.iteration.as_ref()) {
        if let (Some(start_date), Some(due_date)) = (iteration.start_date, iteration.due_date)
            && start_date <= today
        {
            titles_by_dates
                .entry((start_date, due_date))
                .or_insert(&iteration.title);
        }
    }
    titles_by_dates
        .into_iter()
        .rev()
        .map(|((start_date, due_date), title)| StartedIteration {
            title,
            start_date,
            due_date,
        })
        .collect()
}

fn rocket_of(started_iteration: &StartedIteration, closed_work_items: &[&WorkItem]) -> Rocket {
    Rocket {
        title: started_iteration.title.to_string(),
        start_date: started_iteration.start_date,
        due_date: started_iteration.due_date,
        work_item_count: closed_during(started_iteration, closed_work_items).count() as u32,
    }
}

/// What the rocket of the iteration carries, the most recently closed first.
fn rocket_items(
    started_iteration: &StartedIteration,
    closed_work_items: &[&WorkItem],
) -> Vec<RocketItem> {
    let mut rocket_items: Vec<RocketItem> = closed_during(started_iteration, closed_work_items)
        .map(|(work_item, closed_at)| RocketItem {
            work_item_id: work_item.id,
            iid: work_item.iid,
            project_path: work_item.project_path.clone(),
            title: work_item.title.clone(),
            web_url: work_item.web_url.clone(),
            assignees: work_item.assignees.clone(),
            closed_at,
        })
        .collect();
    rocket_items.sort_by_key(|rocket_item| {
        (
            std::cmp::Reverse(rocket_item.closed_at),
            rocket_item.work_item_id,
        )
    });
    rocket_items
}

/// The work items closed on a day (UTC) of the iteration, both dates included, whatever iteration they were planned in;
/// each with the instant it was closed.
fn closed_during<'a>(
    started_iteration: &StartedIteration,
    closed_work_items: &[&'a WorkItem],
) -> impl Iterator<Item = (&'a WorkItem, DateTime<Utc>)> {
    let iteration_dates = started_iteration.start_date..=started_iteration.due_date;
    closed_work_items
        .iter()
        .filter_map(|work_item| Some((*work_item, work_item.closed_at?)))
        .filter(move |(_, closed_at)| iteration_dates.contains(&closed_at.date_naive()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::floor_snapshot::FloorSnapshot;
    use crate::floor_snapshot_fixtures::{closed, snapshot};
    use crate::test_fixtures::{added, december, work_item};
    use chrono::TimeZone;
    use factory_domain::iteration::Iteration;

    fn day(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    /// Three iterations of four weeks that follow each other, as GitLab makes them: no title.
    fn october_iteration() -> Iteration {
        iteration("", day(2026, 10, 25), day(2026, 11, 21))
    }

    fn december_iteration() -> Iteration {
        iteration("", day(2026, 11, 22), day(2026, 12, 19))
    }

    fn january_iteration() -> Iteration {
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
        let mut work_item = work_item(id, &["dev::doing"]);
        work_item.iteration = Some(iteration);
        work_item
    }

    /// A work item of no iteration, closed at that hour (UTC) of that day.
    fn closed_on(id: i64, date: NaiveDate, hour: u32) -> WorkItem {
        let mut work_item = work_item(id, &["dev::go-prod"]);
        work_item.state = "closed".to_string();
        work_item.closed_at = Some(Utc.from_utc_datetime(&date.and_hms_opt(hour, 0, 0).unwrap()));
        work_item
    }

    /// A day of the December iteration.
    fn today() -> NaiveDate {
        day(2026, 12, 14)
    }

    fn silo_with(
        work_items: &[WorkItem],
        closed_work_items: &[&WorkItem],
        today: NaiveDate,
    ) -> Silo {
        silo_of(
            &started_iterations(work_items.iter(), today),
            closed_work_items,
            today,
        )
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
        let work_items = [
            planned_in(1, september),
            planned_in(2, december_iteration()),
            planned_in(3, october_iteration()),
        ];
        let silo = silo_with(&work_items, &[], today());
        let loading = silo.loading_rocket.unwrap();
        assert_eq!(
            (loading.start_date, loading.due_date),
            (day(2026, 11, 22), day(2026, 12, 19))
        );
        assert_eq!(
            windows(&silo.launched_rockets),
            vec![
                (day(2026, 10, 25), day(2026, 11, 21)),
                (day(2026, 9, 27), day(2026, 10, 24))
            ]
        );
    }

    #[test]
    fn an_iteration_that_has_not_started_is_no_rocket() {
        let work_items = [
            planned_in(1, december_iteration()),
            planned_in(2, january_iteration()),
        ];
        let silo = silo_with(&work_items, &[], today());
        assert_eq!(silo.loading_rocket.unwrap().due_date, day(2026, 12, 19));
        assert!(silo.launched_rockets.is_empty());
    }

    #[test]
    fn an_iteration_carried_by_many_work_items_is_one_rocket() {
        let work_items = [
            planned_in(1, october_iteration()),
            planned_in(2, october_iteration()),
            planned_in(3, october_iteration()),
            planned_in(4, december_iteration()),
            planned_in(5, december_iteration()),
        ];
        let silo = silo_with(&work_items, &[], today());
        assert!(silo.loading_rocket.is_some());
        assert_eq!(silo.launched_rockets.len(), 1);
    }

    #[test]
    fn the_title_of_the_iteration_is_the_title_of_the_rocket_and_stays_empty_without_one() {
        let work_items = [
            planned_in(
                1,
                iteration("Sprint 12", day(2026, 11, 22), day(2026, 12, 19)),
            ),
            planned_in(2, october_iteration()),
        ];
        let silo = silo_with(&work_items, &[], today());
        assert_eq!(silo.loading_rocket.unwrap().title, "Sprint 12");
        assert_eq!(silo.launched_rockets[0].title, "");
    }

    #[test]
    fn without_any_iteration_there_is_no_rocket() {
        let shipped = closed_on(1, day(2026, 12, 2), 10);
        let silo = silo_with(std::slice::from_ref(&shipped), &[&shipped], today());
        assert_eq!(
            silo,
            Silo {
                loading_rocket: None,
                loading_rocket_items: vec![],
                launched_rockets: vec![],
                closed_work_item_count: 1,
            }
        );
    }

    // A rocket carries what the line released during its dates.

    #[test]
    fn an_item_closed_during_the_current_iteration_is_in_the_loading_rocket() {
        let shipped = closed_on(7, day(2026, 12, 2), 10);
        let work_items = [
            planned_in(1, december_iteration()),
            planned_in(2, october_iteration()),
        ];
        let silo = silo_with(&work_items, &[&shipped], today());
        assert_eq!(silo.loading_rocket.unwrap().work_item_count, 1);
        assert_eq!(silo.launched_rockets[0].work_item_count, 0);
        assert_eq!(
            silo.loading_rocket_items,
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
        late.iteration = Some(october_iteration());
        let work_items = [planned_in(1, december_iteration()), late.clone()];
        let silo = silo_with(&work_items, &[&late], today());
        assert_eq!(silo.loading_rocket.unwrap().work_item_count, 1);
        assert_eq!(silo.launched_rockets[0].work_item_count, 0);
    }

    #[test]
    fn an_item_closed_during_an_ended_iteration_is_in_that_launched_rocket_and_not_listed() {
        let shipped = closed_on(7, day(2026, 11, 3), 10);
        let work_items = [
            planned_in(1, december_iteration()),
            planned_in(2, october_iteration()),
        ];
        let silo = silo_with(&work_items, &[&shipped], today());
        assert_eq!(silo.launched_rockets[0].work_item_count, 1);
        assert_eq!(silo.loading_rocket.unwrap().work_item_count, 0);
        assert!(silo.loading_rocket_items.is_empty());
    }

    #[test]
    fn the_last_day_of_an_iteration_is_in_its_rocket_and_the_next_day_in_the_next() {
        let last_evening = closed_on(7, day(2026, 12, 19), 23);
        let next_morning = closed_on(8, day(2026, 12, 20), 0);
        let work_items = [
            planned_in(1, december_iteration()),
            planned_in(2, january_iteration()),
        ];
        let silo = silo_with(
            &work_items,
            &[&last_evening, &next_morning],
            day(2027, 1, 14),
        );
        assert_eq!(silo.launched_rockets[0].work_item_count, 1);
        assert_eq!(silo.loading_rocket.unwrap().work_item_count, 1);
        assert_eq!(silo.loading_rocket_items[0].work_item_id, 8);
    }

    #[test]
    fn an_item_closed_before_the_oldest_iteration_is_in_no_rocket() {
        let old = closed_on(7, day(2026, 9, 1), 10);
        let work_items = [
            planned_in(1, december_iteration()),
            planned_in(2, october_iteration()),
        ];
        let silo = silo_with(&work_items, &[&old], today());
        assert_eq!(silo.loading_rocket.unwrap().work_item_count, 0);
        assert_eq!(silo.launched_rockets[0].work_item_count, 0);
        assert!(silo.loading_rocket_items.is_empty());
    }

    /// The iteration of 22 November to 19 December 2026, which contains the `now` of these tests.
    fn in_december(mut work_item: WorkItem) -> WorkItem {
        work_item.iteration = Some(factory_domain::iteration::Iteration {
            title: String::new(),
            start_date: chrono::NaiveDate::from_ymd_opt(2026, 11, 22),
            due_date: chrono::NaiveDate::from_ymd_opt(2026, 12, 19),
        });
        work_item
    }

    fn loaded(floor: &FloorSnapshot, line: usize) -> Vec<i64> {
        floor.line_floors[line]
            .silo
            .loading_rocket_items
            .iter()
            .map(|rocket_item| rocket_item.work_item_id)
            .collect()
    }

    #[test]
    fn every_line_has_a_silo_loaded_with_the_items_closed_on_it() {
        let work_items = [
            in_december(closed(1, &["dev::review"], 8)),
            // Open: in no rocket.
            in_december(work_item(2, &["dev::doing"])),
            // Closed on the feeding line: in its rocket, and not released.
            closed(3, &["spec::draft"], 8),
        ];
        let floor = snapshot(&work_items, &[], &[]);
        assert_eq!(loaded(&floor, 0), vec![3]);
        assert_eq!(loaded(&floor, 1), vec![1]);
        assert_eq!(
            floor.line_floors[1]
                .silo
                .loading_rocket
                .as_ref()
                .unwrap()
                .work_item_count,
            1
        );
        assert!(floor.line_floors[1].silo.launched_rockets.is_empty());
        // A line where nothing was closed has the rocket of the same iteration, empty.
        assert_eq!(
            floor.line_floors[2]
                .silo
                .loading_rocket
                .as_ref()
                .unwrap()
                .work_item_count,
            0
        );
        assert_eq!(
            (
                floor.line_floors[0].released_work_item_count,
                floor.line_floors[1].released_work_item_count,
                floor.released_work_item_count
            ),
            (0, 1, 1)
        );
    }

    #[test]
    fn an_item_that_moved_on_to_the_next_line_is_in_no_rocket_until_it_is_closed_there() {
        let label_changes = [
            added(1, "spec::draft", december(8)),
            added(1, "dev::doing", december(9)),
        ];
        let open = [in_december(work_item(1, &["dev::doing"]))];
        let floor = snapshot(&open, &label_changes, &[]);
        assert_eq!(
            (
                floor.line_floors[0].silo.closed_work_item_count,
                floor.line_floors[1].silo.closed_work_item_count
            ),
            (0, 0)
        );

        // Closed, its labels removed: the history tells its last step was on `dev`.
        let done = [in_december(closed(1, &[], 10))];
        let floor = snapshot(&done, &label_changes, &[]);
        assert_eq!(
            (
                floor.line_floors[0].silo.closed_work_item_count,
                floor.line_floors[1].silo.closed_work_item_count
            ),
            (0, 1)
        );
        assert_eq!(loaded(&floor, 1), vec![1]);
    }

    #[test]
    fn an_item_closed_through_an_exit_or_never_started_is_in_no_rocket() {
        let work_items = [
            in_december(closed(1, &["spec::draft", "spec::no-dev"], 8)),
            in_december(closed(2, &["dev::backlog"], 8)),
        ];
        let floor = snapshot(&work_items, &[], &[]);
        assert!(
            floor
                .line_floors
                .iter()
                .all(|line| line.silo.closed_work_item_count == 0)
        );
    }

    #[test]
    fn without_iterations_the_silo_has_no_rocket_and_keeps_the_total() {
        let floor = snapshot(&[closed(1, &["dev::review"], 8)], &[], &[]);
        let silo = &floor.line_floors[1].silo;
        assert_eq!(
            (silo.loading_rocket.as_ref(), silo.launched_rockets.len()),
            (None, 0)
        );
        assert_eq!(
            (
                silo.closed_work_item_count,
                floor.line_floors[1].released_work_item_count
            ),
            (1, 1)
        );
    }
}
