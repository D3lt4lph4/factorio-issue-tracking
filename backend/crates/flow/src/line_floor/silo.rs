//! The silo of a line: one rocket per iteration, carrying the work items closed during its dates whose last step was on the line.

use crate::positioned_work_item::PositionedWorkItem;
use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use chrono::{DateTime, NaiveDate, Utc};
use factory_domain::work_item::WorkItem;
use serde::Serialize;
use ts_rs::TS;

use crate::positioned_floor::PositionedFloor;

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Silo {
    /// The rocket of the iteration whose dates contain today; `None` when no known iteration does.
    pub loading_rocket: Option<Rocket>,
    /// What the loading rocket carries; empty without one.
    pub loading_rocket_work_items: Vec<RocketWorkItem>,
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
pub struct RocketWorkItem {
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
pub fn silo(positioned_floor: &PositionedFloor, line_index: usize) -> Silo {
    let today: NaiveDate = positioned_floor.snapshot_period.now.date_naive();
    let positioned_work_items: &Vec<PositionedWorkItem<'_>> =
        &positioned_floor.positioned_work_items;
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
    let current_iteration: Option<&StartedIteration<'_>> = started_iterations
        .iter()
        .find(|started_iteration| started_iteration.due_date >= today);
    Silo {
        loading_rocket: current_iteration
            .map(|started_iteration| rocket_of(started_iteration, closed_work_items)),
        loading_rocket_work_items: current_iteration.map_or(vec![], |started_iteration| {
            rocket_work_items(started_iteration, closed_work_items)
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
fn rocket_work_items(
    started_iteration: &StartedIteration,
    closed_work_items: &[&WorkItem],
) -> Vec<RocketWorkItem> {
    let mut rocket_work_items: Vec<RocketWorkItem> =
        closed_during(started_iteration, closed_work_items)
            .map(|(work_item, closed_at)| RocketWorkItem {
                work_item_id: work_item.id,
                iid: work_item.iid,
                project_path: work_item.project_path.clone(),
                title: work_item.title.clone(),
                web_url: work_item.web_url.clone(),
                assignees: work_item.assignees.clone(),
                closed_at,
            })
            .collect();
    rocket_work_items.sort_by_key(|rocket_work_item| {
        (
            std::cmp::Reverse(rocket_work_item.closed_at),
            rocket_work_item.work_item_id,
        )
    });
    rocket_work_items
}

/// The work items closed on a day (UTC) of the iteration, both dates included, whatever iteration they were planned in;
/// each with the instant it was closed.
fn closed_during<'a>(
    started_iteration: &StartedIteration,
    closed_work_items: &[&'a WorkItem],
) -> impl Iterator<Item = (&'a WorkItem, DateTime<Utc>)> {
    let iteration_dates: RangeInclusive<NaiveDate> =
        started_iteration.start_date..=started_iteration.due_date;
    closed_work_items
        .iter()
        .filter_map(|work_item| Some((*work_item, work_item.closed_at?)))
        .filter(move |(_, closed_at)| iteration_dates.contains(&closed_at.date_naive()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::floor_snapshot::FloorSnapshot;
    use crate::line_floor::LineFloor;
    use crate::test_fixtures::*;
    use factory_domain::floor_configuration::FloorConfiguration;
    use factory_domain::iteration::Iteration;
    use factory_domain::label_change::LabelChange;
    use factory_domain::synced_floor::SyncedFloor;

    /// The day written as in `2026-12-19`.
    fn date(iso_date: &str) -> NaiveDate {
        iso_date.parse().unwrap()
    }

    /// The instant (UTC) written as in `2026-12-19 23:00`.
    fn utc(iso_instant: &str) -> DateTime<Utc> {
        format!("{iso_instant}:00Z").parse().unwrap()
    }

    // Four iterations of four weeks that follow each other, as GitLab makes them: no title.

    fn september_iteration() -> Iteration {
        Iteration {
            title: String::new(),
            start_date: Some(date("2026-09-27")),
            due_date: Some(date("2026-10-24")),
        }
    }

    fn october_iteration() -> Iteration {
        Iteration {
            title: String::new(),
            start_date: Some(date("2026-10-25")),
            due_date: Some(date("2026-11-21")),
        }
    }

    fn december_iteration() -> Iteration {
        Iteration {
            title: String::new(),
            start_date: Some(date("2026-11-22")),
            due_date: Some(date("2026-12-19")),
        }
    }

    fn january_iteration() -> Iteration {
        Iteration {
            title: String::new(),
            start_date: Some(date("2026-12-20")),
            due_date: Some(date("2027-01-16")),
        }
    }

    /// One open work item planned in each of these iterations.
    fn planned_in_each(iterations: &[Iteration]) -> Vec<WorkItem> {
        iterations
            .iter()
            .zip(1..)
            .map(|(iteration, work_item_id)| work_item(work_item_id).planned_in(iteration.clone()))
            .collect()
    }

    /// A day of the December iteration.
    fn today() -> NaiveDate {
        date("2026-12-14")
    }

    /// The silo of a line where `closed_work_items` were closed, the iterations being those `work_items` are planned in.
    fn silo_on(today: NaiveDate, work_items: &[WorkItem], closed_work_items: &[&WorkItem]) -> Silo {
        silo_of(
            &started_iterations(work_items.iter(), today),
            closed_work_items,
            today,
        )
    }

    fn rocket_dates(rockets: &[Rocket]) -> Vec<(NaiveDate, NaiveDate)> {
        rockets
            .iter()
            .map(|rocket| (rocket.start_date, rocket.due_date))
            .collect()
    }

    // A rocket is one iteration.

    #[test]
    fn the_rocket_of_the_iteration_containing_today_is_loading() {
        let work_items: Vec<WorkItem> = planned_in_each(&[
            september_iteration(),
            december_iteration(),
            october_iteration(),
        ]);
        let loading_rocket: Rocket = silo_on(today(), &work_items, &[]).loading_rocket.unwrap();
        assert_eq!(loading_rocket.start_date, date("2026-11-22"));
        assert_eq!(loading_rocket.due_date, date("2026-12-19"));
    }

    #[test]
    fn the_rockets_of_the_ended_iterations_are_launched_the_most_recent_first() {
        let work_items: Vec<WorkItem> = planned_in_each(&[
            september_iteration(),
            december_iteration(),
            october_iteration(),
        ]);
        assert_eq!(
            rocket_dates(&silo_on(today(), &work_items, &[]).launched_rockets),
            vec![
                (date("2026-10-25"), date("2026-11-21")),
                (date("2026-09-27"), date("2026-10-24"))
            ]
        );
    }

    #[test]
    fn an_iteration_that_has_not_started_is_no_rocket() {
        let work_items: Vec<WorkItem> =
            planned_in_each(&[december_iteration(), january_iteration()]);
        let silo: Silo = silo_on(today(), &work_items, &[]);
        assert_eq!(silo.loading_rocket.unwrap().due_date, date("2026-12-19"));
        assert!(silo.launched_rockets.is_empty());
    }

    #[test]
    fn an_iteration_carried_by_many_work_items_is_one_rocket() {
        let work_items: Vec<WorkItem> = planned_in_each(&[
            october_iteration(),
            october_iteration(),
            october_iteration(),
            december_iteration(),
            december_iteration(),
        ]);
        let silo: Silo = silo_on(today(), &work_items, &[]);
        assert!(silo.loading_rocket.is_some());
        assert_eq!(silo.launched_rockets.len(), 1);
    }

    #[test]
    fn a_rocket_has_the_title_of_its_iteration_which_may_be_empty() {
        let titled_iteration: Iteration = Iteration {
            title: "Sprint 12".to_string(),
            ..december_iteration()
        };
        let work_items: Vec<WorkItem> = planned_in_each(&[titled_iteration, october_iteration()]);
        let silo: Silo = silo_on(today(), &work_items, &[]);
        assert_eq!(silo.loading_rocket.unwrap().title, "Sprint 12");
        assert_eq!(silo.launched_rockets[0].title, "");
    }

    #[test]
    fn without_any_iteration_there_is_no_rocket() {
        let closed_work_item: WorkItem = work_item(1).closed_on(utc("2026-12-02 10:00"));
        let work_items: [WorkItem; 1] = [closed_work_item.clone()];
        assert_eq!(
            silo_on(today(), &work_items, &[&closed_work_item]),
            Silo {
                loading_rocket: None,
                loading_rocket_work_items: vec![],
                launched_rockets: vec![],
                closed_work_item_count: 1,
            }
        );
    }

    // A rocket carries what the line released during its dates.

    #[test]
    fn a_work_item_closed_during_the_current_iteration_is_in_the_loading_rocket() {
        let closed_work_item: WorkItem = work_item(7).closed_on(utc("2026-12-02 10:00"));
        let work_items: Vec<WorkItem> =
            planned_in_each(&[december_iteration(), october_iteration()]);
        let silo: Silo = silo_on(today(), &work_items, &[&closed_work_item]);
        assert_eq!(silo.loading_rocket.unwrap().work_item_count, 1);
        assert_eq!(silo.launched_rockets[0].work_item_count, 0);
        assert_eq!(
            silo.loading_rocket_work_items,
            vec![RocketWorkItem {
                work_item_id: 7,
                iid: 7,
                project_path: "group/project".to_string(),
                title: "Item 7".to_string(),
                web_url: "https://gitlab.example/group/project/-/issues/7".to_string(),
                assignees: vec![],
                closed_at: utc("2026-12-02 10:00"),
            }]
        );
    }

    #[test]
    fn a_work_item_planned_in_an_earlier_iteration_is_in_the_rocket_of_the_day_it_was_closed() {
        let late_work_item: WorkItem = work_item(7)
            .planned_in(october_iteration())
            .closed_on(utc("2026-12-02 10:00"));
        let work_items: [WorkItem; 2] = [
            work_item(1).planned_in(december_iteration()),
            late_work_item.clone(),
        ];
        let silo: Silo = silo_on(today(), &work_items, &[&late_work_item]);
        assert_eq!(silo.loading_rocket.unwrap().work_item_count, 1);
        assert_eq!(silo.launched_rockets[0].work_item_count, 0);
    }

    #[test]
    fn a_work_item_closed_during_an_ended_iteration_only_counts_in_that_launched_rocket() {
        let closed_work_item: WorkItem = work_item(7).closed_on(utc("2026-11-03 10:00"));
        let work_items: Vec<WorkItem> =
            planned_in_each(&[december_iteration(), october_iteration()]);
        let silo: Silo = silo_on(today(), &work_items, &[&closed_work_item]);
        assert_eq!(silo.launched_rockets[0].work_item_count, 1);
        assert_eq!(silo.loading_rocket.unwrap().work_item_count, 0);
        assert!(silo.loading_rocket_work_items.is_empty());
    }

    #[test]
    fn an_iteration_ends_with_its_last_day() {
        let closed_on_the_last_evening: WorkItem = work_item(7).closed_on(utc("2026-12-19 23:00"));
        let closed_the_next_morning: WorkItem = work_item(8).closed_on(utc("2026-12-20 00:00"));
        let work_items: Vec<WorkItem> =
            planned_in_each(&[december_iteration(), january_iteration()]);
        let silo: Silo = silo_on(
            date("2027-01-14"),
            &work_items,
            &[&closed_on_the_last_evening, &closed_the_next_morning],
        );
        assert_eq!(silo.launched_rockets[0].work_item_count, 1);
        assert_eq!(silo.loading_rocket.unwrap().work_item_count, 1);
        assert_eq!(silo.loading_rocket_work_items[0].work_item_id, 8);
    }

    #[test]
    fn a_work_item_closed_before_the_oldest_iteration_is_in_no_rocket() {
        let old_work_item: WorkItem = work_item(7).closed_on(utc("2026-09-01 10:00"));
        let work_items: Vec<WorkItem> =
            planned_in_each(&[december_iteration(), october_iteration()]);
        let silo: Silo = silo_on(today(), &work_items, &[&old_work_item]);
        assert_eq!(silo.loading_rocket.unwrap().work_item_count, 0);
        assert_eq!(silo.launched_rockets[0].work_item_count, 0);
        assert!(silo.loading_rocket_work_items.is_empty());
    }

    // The silos on the whole floor, on 11 December: a day of the December iteration.

    fn floor_with_history(work_items: &[WorkItem], label_changes: &[LabelChange]) -> FloorSnapshot {
        floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &SyncedFloor {
                label_changes: label_changes.to_vec(),
                ..synced_work_items(work_items)
            },
        )
    }

    /// Work item 1 closed on `dev`, 2 still open on it, 3 closed on `spec`, which feeds it; nothing on the third line.
    fn floor_with_a_work_item_closed_on_two_lines() -> FloorSnapshot {
        floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &synced_work_items(&[
                work_item(1)
                    .labelled(&["dev::review"])
                    .planned_in(december_iteration())
                    .closed_on(december(8)),
                work_item(2)
                    .labelled(&["dev::doing"])
                    .planned_in(december_iteration()),
                work_item(3)
                    .labelled(&["spec::draft"])
                    .closed_on(december(8)),
            ]),
        )
    }

    #[test]
    fn the_silo_of_each_line_lists_the_work_items_closed_on_it() {
        let floor_snapshot: FloorSnapshot = floor_with_a_work_item_closed_on_two_lines();
        let loaded_work_item_ids = |line_index: usize| {
            work_item_ids(
                &floor_snapshot.line_floors[line_index]
                    .silo
                    .loading_rocket_work_items,
            )
        };
        assert_eq!(loaded_work_item_ids(0), vec![3]);
        assert_eq!(loaded_work_item_ids(1), vec![1]);
    }

    #[test]
    fn a_line_where_nothing_was_closed_has_an_empty_rocket_of_the_same_iteration() {
        let floor_snapshot: FloorSnapshot = floor_with_a_work_item_closed_on_two_lines();
        let loading_rocket = |line_index: usize| {
            let silo: &Silo = &floor_snapshot.line_floors[line_index].silo;
            silo.loading_rocket.clone().unwrap()
        };
        assert_eq!(loading_rocket(1).work_item_count, 1);
        assert_eq!(loading_rocket(2).work_item_count, 0);
        assert_eq!(loading_rocket(2).due_date, loading_rocket(1).due_date);
    }

    #[test]
    fn no_rocket_is_launched_before_an_iteration_ends() {
        let floor_snapshot: FloorSnapshot = floor_with_a_work_item_closed_on_two_lines();
        assert!(
            floor_snapshot.line_floors[1]
                .silo
                .launched_rockets
                .is_empty()
        );
    }

    #[test]
    fn a_work_item_in_the_rocket_of_a_feeding_line_is_not_released() {
        let floor_snapshot: FloorSnapshot = floor_with_a_work_item_closed_on_two_lines();
        assert_eq!(floor_snapshot.line_floors[0].released_work_item_count, 0);
        assert_eq!(floor_snapshot.line_floors[1].released_work_item_count, 1);
        assert_eq!(floor_snapshot.released_work_item_count, 1);
    }

    /// The label changes of a work item that went from `spec` to `dev`.
    fn moved_from_spec_to_dev(work_item_id: i64) -> [LabelChange; 2] {
        [
            added(work_item_id, "spec::draft", december(8)),
            added(work_item_id, "dev::doing", december(9)),
        ]
    }

    #[test]
    fn an_open_work_item_that_moved_on_to_the_next_line_is_in_no_rocket() {
        let open_work_item: WorkItem = work_item(1)
            .labelled(&["dev::doing"])
            .planned_in(december_iteration());
        let floor_snapshot: FloorSnapshot =
            floor_with_history(&[open_work_item], &moved_from_spec_to_dev(1));
        assert_eq!(floor_snapshot.line_floors[0].silo.closed_work_item_count, 0);
        assert_eq!(floor_snapshot.line_floors[1].silo.closed_work_item_count, 0);
    }

    #[test]
    fn a_closed_work_item_without_labels_is_in_the_rocket_of_the_line_of_its_last_step() {
        let closed_work_item: WorkItem = work_item(1)
            .planned_in(december_iteration())
            .closed_on(december(10));
        let floor_snapshot: FloorSnapshot =
            floor_with_history(&[closed_work_item], &moved_from_spec_to_dev(1));
        assert_eq!(floor_snapshot.line_floors[0].silo.closed_work_item_count, 0);
        let dev_silo: &Silo = &floor_snapshot.line_floors[1].silo;
        assert_eq!(dev_silo.closed_work_item_count, 1);
        assert_eq!(work_item_ids(&dev_silo.loading_rocket_work_items), vec![1]);
    }

    #[test]
    fn a_work_item_closed_through_an_exit_or_never_started_is_in_no_rocket() {
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &synced_work_items(&[
                work_item(1)
                    .labelled(&["spec::draft", "spec::no-dev"])
                    .planned_in(december_iteration())
                    .closed_on(december(8)),
                work_item(2)
                    .labelled(&["dev::backlog"])
                    .planned_in(december_iteration())
                    .closed_on(december(8)),
            ]),
        );
        assert!(
            floor_snapshot
                .line_floors
                .iter()
                .all(|line_floor| line_floor.silo.closed_work_item_count == 0)
        );
    }

    #[test]
    fn the_train_of_a_line_carries_no_work_item_closed_through_an_exit() {
        let floor_configuration: FloorConfiguration = floor_configuration(vec![
            line("support")
                .with_step(step("support::doing"))
                .with_exit("support::refused")
                .shipping_by_train(),
        ]);
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &floor_configuration,
            &synced_work_items(&[
                work_item(1)
                    .labelled(&["support::doing", "support::refused"])
                    .planned_in(december_iteration())
                    .closed_on(december(8)),
                work_item(2)
                    .labelled(&["support::doing"])
                    .planned_in(december_iteration())
                    .closed_on(december(8)),
            ]),
        );
        let support_floor: &LineFloor = &floor_snapshot.line_floors[0];
        assert_eq!(
            work_item_ids(&support_floor.silo.loading_rocket_work_items),
            vec![2]
        );
        assert_eq!(support_floor.released_work_item_count, 1);
    }

    /// Work item 1 closed on `dev`, planned in no iteration.
    fn dev_floor_without_iteration() -> LineFloor {
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &synced_work_items(&[work_item(1)
                .labelled(&["dev::review"])
                .closed_on(december(8))]),
        );
        floor_snapshot.line_floors[1].clone()
    }

    #[test]
    fn the_silo_of_a_line_has_no_rocket_without_an_iteration() {
        let silo: Silo = dev_floor_without_iteration().silo;
        assert_eq!(silo.loading_rocket, None);
        assert_eq!(silo.launched_rockets.len(), 0);
    }

    #[test]
    fn a_silo_without_rocket_still_counts_the_work_items_closed_on_its_line() {
        let dev_floor: LineFloor = dev_floor_without_iteration();
        assert_eq!(dev_floor.silo.closed_work_item_count, 1);
        assert_eq!(dev_floor.released_work_item_count, 1);
    }
}
