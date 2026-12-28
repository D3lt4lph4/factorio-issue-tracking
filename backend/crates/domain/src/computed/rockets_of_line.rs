//! The silo of a line: one rocket per iteration, carrying the work items closed during its dates whose last step was on the line.

use crate::computed::place_of_work_item::positioned_work_item::PositionedWorkItem;
use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use crate::aggregates::synced_work_item::work_item::WorkItem;
use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use ts_rs::TS;

use crate::computed::place_of_work_item::positioned_floor::PositionedFloor;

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
    let work_items =
        positioned_work_items
            .iter()
            .map(|positioned_work_item: &PositionedWorkItem<'_>| {
                positioned_work_item.work_item_with_history.work_item
            });
    let work_items_closed_on_line: Vec<&WorkItem> = positioned_work_items
        .iter()
        .filter(|positioned_work_item: &&PositionedWorkItem<'_>| {
            positioned_work_item.closed_on_line_index == Some(line_index)
        })
        .map(|positioned_work_item: &PositionedWorkItem<'_>| {
            positioned_work_item.work_item_with_history.work_item
        })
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
        .find(|started_iteration: &&StartedIteration<'_>| started_iteration.due_date >= today);
    Silo {
        loading_rocket: current_iteration.map(|started_iteration: &StartedIteration<'_>| {
            rocket_of(started_iteration, closed_work_items)
        }),
        loading_rocket_work_items: current_iteration.map_or(
            vec![],
            |started_iteration: &StartedIteration<'_>| {
                rocket_work_items(started_iteration, closed_work_items)
            },
        ),
        launched_rockets: started_iterations
            .iter()
            .filter(|started_iteration: &&StartedIteration<'_>| started_iteration.due_date < today)
            .map(|started_iteration: &StartedIteration<'_>| {
                rocket_of(started_iteration, closed_work_items)
            })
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
    for iteration in work_items.filter_map(|work_item: &WorkItem| work_item.iteration.as_ref()) {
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
        .map(
            |((start_date, due_date), title): ((NaiveDate, NaiveDate), &str)| StartedIteration {
                title,
                start_date,
                due_date,
            },
        )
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
            .map(
                |(work_item, closed_at): (&WorkItem, DateTime<Utc>)| RocketWorkItem {
                    work_item_id: work_item.id,
                    iid: work_item.iid,
                    project_path: work_item.project_path.clone(),
                    title: work_item.title.clone(),
                    web_url: work_item.web_url.clone(),
                    assignees: work_item.assignees.clone(),
                    closed_at,
                },
            )
            .collect();
    rocket_work_items.sort_by_key(|rocket_work_item: &RocketWorkItem| {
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
        .filter_map(|work_item: &&WorkItem| Some((*work_item, work_item.closed_at?)))
        .filter(move |(_, closed_at): &(&WorkItem, DateTime<Utc>)| {
            iteration_dates.contains(&closed_at.date_naive())
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aggregates::synced_work_item::iteration::Iteration;
    use crate::computed::floor_plan::FloorConfiguration;
    use crate::computed::served_floor::floor_snapshot::FloorSnapshot;
    use crate::computed::served_floor::line_floor::LineFloor;
    use crate::computed::synced_floor::SyncedFloor;
    use crate::test_fixtures::*;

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
        iteration()
            .starting_on(date("2026-09-27"))
            .ending_on(date("2026-10-24"))
    }

    fn october_iteration() -> Iteration {
        iteration()
            .starting_on(date("2026-10-25"))
            .ending_on(date("2026-11-21"))
    }

    fn december_iteration() -> Iteration {
        iteration()
            .starting_on(date("2026-11-22"))
            .ending_on(date("2026-12-19"))
    }

    fn january_iteration() -> Iteration {
        iteration()
            .starting_on(date("2026-12-20"))
            .ending_on(date("2027-01-16"))
    }

    fn day_of_december_iteration() -> NaiveDate {
        date("2026-12-14")
    }

    fn during_december_iteration() -> DateTime<Utc> {
        utc("2026-12-02 10:00")
    }

    fn during_october_iteration() -> DateTime<Utc> {
        utc("2026-11-03 10:00")
    }

    /// One open work item planned in each of these iterations.
    fn planned_in_each(iterations: &[Iteration]) -> Vec<WorkItem> {
        iterations
            .iter()
            .map(|iteration: &Iteration| any_work_item().planned_in(iteration.clone()))
            .collect()
    }

    /// The silo of a line where `closed_work_items` were closed, the iterations being those `work_items` are planned in.
    fn silo_on(today: NaiveDate, work_items: &[WorkItem], closed_work_items: &[&WorkItem]) -> Silo {
        silo_of(
            &started_iterations(work_items.iter(), today),
            closed_work_items,
            today,
        )
    }

    /// The silo of a line where that work item was closed, on a day of the December iteration, October's being over.
    fn silo_in_december_after_closing(closed_work_item: &WorkItem) -> Silo {
        silo_on(
            day_of_december_iteration(),
            &planned_in_each(&[december_iteration(), october_iteration()]),
            &[closed_work_item],
        )
    }

    fn rocket_dates(rockets: &[Rocket]) -> Vec<(NaiveDate, NaiveDate)> {
        rockets
            .iter()
            .map(|rocket: &Rocket| (rocket.start_date, rocket.due_date))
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
        let loading_rocket: Rocket = silo_on(day_of_december_iteration(), &work_items, &[])
            .loading_rocket
            .unwrap();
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
            rocket_dates(&silo_on(day_of_december_iteration(), &work_items, &[]).launched_rockets),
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
        let silo: Silo = silo_on(day_of_december_iteration(), &work_items, &[]);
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
        let silo: Silo = silo_on(day_of_december_iteration(), &work_items, &[]);
        assert!(silo.loading_rocket.is_some());
        assert_eq!(silo.launched_rockets.len(), 1);
    }

    #[test]
    fn a_rocket_has_the_title_of_its_iteration() {
        let titled_iteration: Iteration = Iteration {
            title: "Sprint 12".to_string(),
            ..december_iteration()
        };
        let work_items: Vec<WorkItem> = planned_in_each(&[titled_iteration]);
        let silo: Silo = silo_on(day_of_december_iteration(), &work_items, &[]);
        assert_eq!(silo.loading_rocket.unwrap().title, "Sprint 12");
    }

    #[test]
    fn the_rocket_of_an_iteration_without_title_has_an_empty_one() {
        let work_items: Vec<WorkItem> = planned_in_each(&[december_iteration()]);
        let silo: Silo = silo_on(day_of_december_iteration(), &work_items, &[]);
        assert_eq!(silo.loading_rocket.unwrap().title, "");
    }

    #[test]
    fn without_any_iteration_a_silo_has_no_rocket_and_still_counts_its_closed_work_items() {
        let closed_work_item: WorkItem = any_work_item().closed_on(during_december_iteration());
        let work_items: [WorkItem; 1] = [closed_work_item.clone()];
        assert_eq!(
            silo_on(
                day_of_december_iteration(),
                &work_items,
                &[&closed_work_item]
            ),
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
    fn a_work_item_closed_during_the_current_iteration_only_counts_in_the_loading_rocket() {
        let closed_work_item: WorkItem = any_work_item().closed_on(during_december_iteration());
        let silo: Silo = silo_in_december_after_closing(&closed_work_item);
        assert_eq!(silo.loading_rocket.unwrap().work_item_count, 1);
        assert_eq!(silo.launched_rockets[0].work_item_count, 0);
    }

    #[test]
    fn the_loading_rocket_lists_its_work_items_as_gitlab_tells_them() {
        let closed_work_item: WorkItem = any_work_item().closed_on(during_december_iteration());
        assert_eq!(
            silo_in_december_after_closing(&closed_work_item).loading_rocket_work_items,
            vec![RocketWorkItem {
                work_item_id: closed_work_item.id,
                iid: closed_work_item.iid,
                project_path: closed_work_item.project_path,
                title: closed_work_item.title,
                web_url: closed_work_item.web_url,
                assignees: closed_work_item.assignees,
                closed_at: during_december_iteration(),
            }]
        );
    }

    #[test]
    fn a_work_item_planned_in_an_earlier_iteration_is_in_the_rocket_of_the_day_it_was_closed() {
        let late_work_item: WorkItem = any_work_item()
            .planned_in(october_iteration())
            .closed_on(during_december_iteration());
        let silo: Silo = silo_in_december_after_closing(&late_work_item);
        assert_eq!(silo.loading_rocket.unwrap().work_item_count, 1);
        assert_eq!(silo.launched_rockets[0].work_item_count, 0);
    }

    #[test]
    fn a_work_item_closed_during_an_ended_iteration_only_counts_in_that_launched_rocket() {
        let closed_work_item: WorkItem = any_work_item().closed_on(during_october_iteration());
        let silo: Silo = silo_in_december_after_closing(&closed_work_item);
        assert_eq!(silo.launched_rockets[0].work_item_count, 1);
        assert_eq!(silo.loading_rocket.unwrap().work_item_count, 0);
        assert!(silo.loading_rocket_work_items.is_empty());
    }

    #[test]
    fn an_iteration_ends_with_its_last_day() {
        let work_item_closed_on_the_last_evening: WorkItem =
            any_work_item().closed_on(utc("2026-12-19 23:00"));
        let work_item_closed_the_next_morning: WorkItem =
            any_work_item().closed_on(utc("2026-12-20 00:00"));
        let day_of_january_iteration: NaiveDate = date("2027-01-14");
        let silo: Silo = silo_on(
            day_of_january_iteration,
            &planned_in_each(&[december_iteration(), january_iteration()]),
            &[
                &work_item_closed_on_the_last_evening,
                &work_item_closed_the_next_morning,
            ],
        );
        assert_eq!(silo.launched_rockets[0].work_item_count, 1);
        assert_eq!(
            work_item_ids(&silo.loading_rocket_work_items),
            vec![work_item_closed_the_next_morning.id]
        );
    }

    #[test]
    fn a_work_item_closed_before_the_oldest_iteration_is_in_no_rocket() {
        let before_october_iteration: DateTime<Utc> = utc("2026-09-01 10:00");
        let old_work_item: WorkItem = any_work_item().closed_on(before_october_iteration);
        let silo: Silo = silo_in_december_after_closing(&old_work_item);
        assert_eq!(silo.loading_rocket.unwrap().work_item_count, 0);
        assert_eq!(silo.launched_rockets[0].work_item_count, 0);
        assert!(silo.loading_rocket_work_items.is_empty());
    }

    // The silos on the whole floor, on 11 December: a day of the December iteration.

    const CLOSED_ON_DEV_ID: i64 = 1;
    const OPEN_ON_DEV_ID: i64 = 2;
    const CLOSED_ON_SPEC_ID: i64 = 3;

    /// Work items closed on `dev` and on `spec`, which feeds it; nothing on the third line, `empty`.
    fn floor_with_a_work_item_closed_on_two_lines() -> FloorSnapshot {
        floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &synced_floor_of(&[
                work_item(CLOSED_ON_DEV_ID)
                    .labelled(&["cat::dev", "dev::review"])
                    .planned_in(december_iteration())
                    .closed_on(december(8)),
                work_item(OPEN_ON_DEV_ID)
                    .labelled(&["cat::dev", "dev::doing"])
                    .planned_in(december_iteration()),
                work_item(CLOSED_ON_SPEC_ID)
                    .labelled(&["cat::spec", "spec::draft"])
                    .closed_on(december(8)),
            ]),
        )
    }

    #[test]
    fn the_silo_of_each_line_lists_the_work_items_closed_on_it() {
        let floor_snapshot: FloorSnapshot = floor_with_a_work_item_closed_on_two_lines();
        let loaded_work_item_ids = |line_key: &str| -> Vec<i64> {
            let silo: &Silo = &line_floor_of(&floor_snapshot, line_key).silo;
            work_item_ids(&silo.loading_rocket_work_items)
        };
        assert_eq!(loaded_work_item_ids("spec"), vec![CLOSED_ON_SPEC_ID]);
        assert_eq!(loaded_work_item_ids("dev"), vec![CLOSED_ON_DEV_ID]);
    }

    #[test]
    fn a_line_where_nothing_was_closed_has_an_empty_rocket_of_the_same_iteration() {
        let floor_snapshot: FloorSnapshot = floor_with_a_work_item_closed_on_two_lines();
        let loading_rocket = |line_key: &str| -> Rocket {
            let silo: &Silo = &line_floor_of(&floor_snapshot, line_key).silo;
            silo.loading_rocket.clone().unwrap()
        };
        assert_eq!(loading_rocket("dev").work_item_count, 1);
        assert_eq!(loading_rocket("empty").work_item_count, 0);
        assert_eq!(
            loading_rocket("empty").due_date,
            loading_rocket("dev").due_date
        );
    }

    #[test]
    fn no_rocket_is_launched_before_an_iteration_ends() {
        let floor_snapshot: FloorSnapshot = floor_with_a_work_item_closed_on_two_lines();
        assert!(
            line_floor_of(&floor_snapshot, "dev")
                .silo
                .launched_rockets
                .is_empty()
        );
    }

    #[test]
    fn a_work_item_in_the_rocket_of_a_feeding_line_is_not_released() {
        let floor_snapshot: FloorSnapshot = floor_with_a_work_item_closed_on_two_lines();
        let spec_line_floor: &LineFloor = line_floor_of(&floor_snapshot, "spec");
        assert_eq!(
            work_item_ids(&spec_line_floor.silo.loading_rocket_work_items),
            vec![CLOSED_ON_SPEC_ID]
        );
        assert_eq!(spec_line_floor.released_work_item_count, 0);
    }

    /// The floor with this work item only, which went from `spec` to `dev`.
    fn floor_after_moving_from_spec_to_dev(work_item: WorkItem) -> FloorSnapshot {
        floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &SyncedFloor {
                label_changes: vec![
                    added(work_item.id, "cat::spec", december(8)),
                    added(work_item.id, "spec::draft", december(8)),
                    added(work_item.id, "cat::dev", december(9)),
                    added(work_item.id, "dev::doing", december(9)),
                ],
                ..synced_floor_of(&[work_item])
            },
        )
    }

    #[test]
    fn an_open_work_item_that_moved_on_to_the_next_line_is_in_no_rocket() {
        let open_work_item: WorkItem = any_work_item()
            .labelled(&["cat::dev", "dev::doing"])
            .planned_in(december_iteration());
        let floor_snapshot: FloorSnapshot = floor_after_moving_from_spec_to_dev(open_work_item);
        assert!(no_line_closed_a_work_item(&floor_snapshot));
    }

    fn no_line_closed_a_work_item(floor_snapshot: &FloorSnapshot) -> bool {
        floor_snapshot
            .line_floors
            .iter()
            .all(|line_floor: &LineFloor| line_floor.silo.closed_work_item_count == 0)
    }

    #[test]
    fn a_closed_work_item_without_labels_is_only_in_the_rocket_of_the_last_line_it_was_on() {
        let closed_work_item: WorkItem = any_work_item()
            .planned_in(december_iteration())
            .closed_on(december(10));
        let closed_work_item_id: i64 = closed_work_item.id;
        let floor_snapshot: FloorSnapshot = floor_after_moving_from_spec_to_dev(closed_work_item);
        let spec_silo: &Silo = &line_floor_of(&floor_snapshot, "spec").silo;
        let dev_silo: &Silo = &line_floor_of(&floor_snapshot, "dev").silo;
        assert_eq!(spec_silo.closed_work_item_count, 0);
        assert_eq!(dev_silo.closed_work_item_count, 1);
        assert_eq!(
            work_item_ids(&dev_silo.loading_rocket_work_items),
            vec![closed_work_item_id]
        );
    }

    #[test]
    fn a_work_item_closed_through_an_exit_is_in_no_rocket() {
        let work_item_closed_through_exit: WorkItem = any_work_item()
            .labelled(&["cat::spec", "spec::draft", "spec::no-dev"])
            .planned_in(december_iteration())
            .closed_on(december(8));
        assert!(no_line_closed_a_work_item(&floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &synced_floor_of(&[work_item_closed_through_exit]),
        )));
    }

    #[test]
    fn a_work_item_closed_in_the_storage_is_in_no_rocket() {
        let work_item_closed_before_it_started: WorkItem = any_work_item()
            .labelled(&["cat::dev", "dev::backlog"])
            .planned_in(december_iteration())
            .closed_on(december(8));
        assert!(no_line_closed_a_work_item(&floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &synced_floor_of(&[work_item_closed_before_it_started]),
        )));
    }

    const REFUSED_ID: i64 = 1;
    const ANSWERED_ID: i64 = 2;

    /// The only line of its floor, shipping by train, with a work item closed through its exit and one closed at its step.
    fn support_floor_shipping_by_train() -> LineFloor {
        let floor_configuration: FloorConfiguration = floor_configuration(vec![
            line("support")
                .with_step(step("support::doing"))
                .with_exit("support::refused")
                .shipping_by_train(),
        ]);
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &floor_configuration,
            &synced_floor_of(&[
                work_item(REFUSED_ID)
                    .labelled(&["cat::support", "support::doing", "support::refused"])
                    .planned_in(december_iteration())
                    .closed_on(december(8)),
                work_item(ANSWERED_ID)
                    .labelled(&["cat::support", "support::doing"])
                    .planned_in(december_iteration())
                    .closed_on(december(8)),
            ]),
        );
        line_floor_of(&floor_snapshot, "support").clone()
    }

    #[test]
    fn the_train_of_a_line_carries_no_work_item_closed_through_an_exit() {
        assert_eq!(
            work_item_ids(
                &support_floor_shipping_by_train()
                    .silo
                    .loading_rocket_work_items
            ),
            vec![ANSWERED_ID]
        );
    }

    #[test]
    fn a_line_shipping_by_train_does_not_release_a_work_item_closed_through_an_exit() {
        assert_eq!(
            support_floor_shipping_by_train().released_work_item_count,
            1
        );
    }

    /// The line `dev` with one work item closed on it, planned in no iteration.
    fn dev_floor_without_iteration() -> LineFloor {
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &synced_floor_of(&[any_work_item()
                .labelled(&["cat::dev", "dev::review"])
                .closed_on(december(8))]),
        );
        line_floor_of(&floor_snapshot, "dev").clone()
    }

    #[test]
    fn the_silo_of_a_line_has_no_rocket_without_an_iteration() {
        let silo: Silo = dev_floor_without_iteration().silo;
        assert_eq!(silo.loading_rocket, None);
        assert!(silo.launched_rockets.is_empty());
    }

    #[test]
    fn a_silo_without_rocket_still_counts_the_work_items_closed_on_its_line() {
        assert_eq!(dev_floor_without_iteration().silo.closed_work_item_count, 1);
    }

    #[test]
    fn a_work_item_closed_during_no_iteration_is_released() {
        assert_eq!(dev_floor_without_iteration().released_work_item_count, 1);
    }
}
