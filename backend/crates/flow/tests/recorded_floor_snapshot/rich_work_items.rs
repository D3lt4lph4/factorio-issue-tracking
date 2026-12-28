//! The work items of the rich floor. The title of each says why it is there.

use chrono::NaiveDate;
use factory_domain::aggregates::synced_work_item::iteration::Iteration;
use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;

use crate::rich_floor_configuration::{BILLING_ID, CLOSED_EPIC_ID, PORTAL_ID};
use crate::work_item_with_history::{
    WorkItemWithHistory, december, merge_request, november, work_item,
};

pub fn rich_work_items() -> Vec<WorkItemWithHistory> {
    [
        at_the_steps_of_the_feeding_line(),
        at_the_steps_of_development(),
        in_the_storage_of_development(),
        in_the_parked_tanks(),
        on_the_support_belts(),
        on_the_bugs_and_operations_lines(),
        spilled_work_items(),
        ore_work_items(),
        through_an_exit(),
        closed_on_a_line(),
        closed_in_no_rocket(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

pub fn merge_request_without_work_item() -> MergeRequest {
    merge_request(990, "acme/product/api")
}

fn day_of_december(day: u32) -> NaiveDate {
    december(day).date_naive()
}

/// The current iteration that started last: its rocket is loading.
fn current_sprint() -> Iteration {
    Iteration {
        title: "Sprint 25".to_string(),
        start_date: Some(day_of_december(14)),
        due_date: Some(day_of_december(24)),
    }
}

/// Current too, but started before the sprint.
fn current_quarter() -> Iteration {
    Iteration {
        title: "Fourth quarter".to_string(),
        start_date: Some(november(1).date_naive()),
        due_date: Some(day_of_december(31)),
    }
}

fn ended_sprint() -> Iteration {
    Iteration {
        title: "Sprint 24".to_string(),
        start_date: Some(november(30).date_naive()),
        due_date: Some(day_of_december(11)),
    }
}

fn ended_iteration_without_title() -> Iteration {
    Iteration {
        title: String::new(),
        start_date: Some(november(16).date_naive()),
        due_date: Some(november(27).date_naive()),
    }
}

fn iteration_to_come() -> Iteration {
    Iteration {
        title: "Sprint 26".to_string(),
        start_date: Some(day_of_december(28)),
        due_date: Some(day_of_december(31)),
    }
}

fn iteration_without_start_date() -> Iteration {
    Iteration {
        title: "Someday".to_string(),
        start_date: None,
        due_date: Some(day_of_december(18)),
    }
}

fn at_the_steps_of_the_feeding_line() -> Vec<WorkItemWithHistory> {
    vec![
        work_item(
            101,
            "TASK-101 blocked by the bottleneck of the development line",
        )
        .with_labels(&["cat::spec"])
        .label_added("spec::draft", december(15))
        .of_feature(BILLING_ID)
        .planned_in(current_quarter())
        .assigned_to(&["ana", "bob"]),
    ]
}

fn at_the_steps_of_development() -> Vec<WorkItemWithHistory> {
    vec![
        // Two work items entered at the same instant: the lower id goes first, whatever the order they are read in.
        work_item(203, "TASK-203 waits, entered at the same instant as 202")
            .with_labels(&["cat::dev"])
            .label_added("dev::doing", december(14))
            .planned_in(iteration_to_come()),
        work_item(202, "TASK-202 waits, entered at the same instant as 203")
            .with_labels(&["cat::dev"])
            .label_added("dev::doing", december(14))
            .due_on(day_of_december(17))
            .of_feature(CLOSED_EPIC_ID),
        work_item(201, "TASK-201 in work far beyond its expected time")
            .with_labels(&["cat::dev"])
            .label_added("dev::doing", december(1))
            .due_on(day_of_december(15))
            .of_feature(BILLING_ID)
            .of_feature(PORTAL_ID),
        work_item(204, "No identifier, fails both checks, no date")
            .without_description()
            .with_labels(&["cat::dev"])
            .label_added("dev::doing", december(16)),
        work_item(
            205,
            "TASK-205 carries two step labels, the last entered counts",
        )
        .with_labels(&["cat::dev"])
        .label_added("dev::review", december(11))
        .label_added("dev::doing", december(10))
        .planned_in(current_sprint())
        .with_merge_request(MergeRequest {
            reviewers: vec!["ana".to_string(), "bob".to_string()],
            ..merge_request(901, "acme/product/api")
        }),
        work_item(206, "TASK-206 has only an abandoned merge request")
            .with_labels(&["cat::dev"])
            .label_added("dev::review", december(15))
            .planned_in(iteration_without_start_date())
            .with_merge_request(MergeRequest {
                state: "closed".to_string(),
                ..merge_request(902, "acme/product/api")
            }),
        work_item(207, "TASK-207 has two merge requests, one without reviewer")
            .with_labels(&["cat::dev"])
            .label_added("dev::review", december(8))
            .label_removed("dev::review", december(9))
            .label_added("dev::review", december(16))
            .due_on(day_of_december(31))
            .of_feature(PORTAL_ID)
            .with_merge_request(MergeRequest {
                state: "merged".to_string(),
                reviewers: vec!["cleo".to_string()],
                merged_at: Some(december(15)),
                ..merge_request(904, "acme/product/web")
            })
            .with_merge_request(merge_request(903, "acme/product/api")),
        work_item(
            208,
            "TASK-208 carries two step labels entered at the same instant",
        )
        .with_labels(&["cat::dev", "dev::release", "dev::doing"])
        .in_state("locked"),
        work_item(
            209,
            "TASK-209 carries a step label and the storage label: it has started",
        )
        .with_labels(&["cat::dev", "dev::backlog"])
        .label_added("dev::release", december(16)),
        work_item(
            210,
            "TASK-210 carries the main labels and the step labels of two lines",
        )
        .with_labels(&["cat::spec", "cat::dev"])
        .label_added("spec::draft", december(7))
        .label_added("dev::doing", december(9))
        .due_on(day_of_december(16)),
    ]
}

fn in_the_storage_of_development() -> Vec<WorkItemWithHistory> {
    vec![
        work_item(301, "TASK-301 stored without priority")
            .with_labels(&["cat::dev"])
            .label_added("dev::backlog", december(2)),
        work_item(302, "TASK-302 stored with priority 2")
            .with_labels(&["cat::dev", "priority::2"])
            .label_added("dev::backlog", december(3))
            .of_feature(BILLING_ID),
        work_item(303, "TASK-303 stored with priority 1, recently")
            .with_labels(&["cat::dev", "priority::1"])
            .label_added("dev::backlog", december(11))
            .assigned_to(&["cleo"]),
        work_item(304, "TASK-304 stored with priorities 3 and 1, for longer")
            .with_labels(&["cat::dev", "priority::3", "priority::1", "Haropa"])
            .label_added("dev::backlog", december(4)),
        work_item(
            305,
            "Stored without identifier, its priority is not a number",
        )
        .with_labels(&["cat::dev", "priority::high", "dev::backlog"]),
    ]
}

fn in_the_parked_tanks() -> Vec<WorkItemWithHistory> {
    vec![
        work_item(311, "TASK-311 parked while it carries a step label")
            .with_labels(&["cat::dev", "dev::on-hold"])
            .label_added("dev::doing", december(3))
            .last_touched_at(december(9))
            .of_feature(BILLING_ID),
        work_item(312, "TASK-312 parked for longer, from the storage")
            .with_labels(&["cat::dev", "dev::on-hold", "dev::backlog"])
            .last_touched_at(december(3)),
        work_item(
            313,
            "TASK-313 carries the labels of two tanks: the first holds it",
        )
        .with_labels(&["cat::dev", "waiting::client", "dev::on-hold"])
        .last_touched_at(december(5)),
        work_item(314, "TASK-314 waits for the client")
            .with_labels(&["cat::dev", "waiting::client"])
            .in_project("acme/clients/rouen/portal"),
        work_item(315, "TASK-315 parked on the first belt that takes it").with_labels(&[
            "cat::support",
            "support::stale",
            "Haropa",
        ]),
    ]
}

fn on_the_support_belts() -> Vec<WorkItemWithHistory> {
    vec![
        work_item(
            401,
            "TASK-401 an e-mail of the client told by its project path",
        )
        .in_project("acme/clients/haropa")
        .created_by_email()
        .with_labels(&["cat::support"])
        .label_added("support::analysis", december(16)),
        work_item(
            402,
            "TASK-402 of the client told by its label, not an e-mail",
        )
        .with_labels(&["cat::support", "Haropa"])
        .label_added("support::answer", december(14)),
        work_item(
            403,
            "TASK-403 the label of a client wins over the project of another",
        )
        .in_project("acme/clients/rouen/portal")
        .with_labels(&["cat::support", "Haropa", "urgency::1"])
        .label_added("support::inbox", december(10)),
        work_item(404, "TASK-404 an e-mail of another client")
            .in_project("acme/clients/rouen/portal")
            .created_by_email()
            .with_labels(&["cat::support"])
            .label_added("support::answer", december(11)),
        work_item(405, "TASK-405 of no client: only whole path segments count")
            .in_project("acme/clients/haropa-test")
            .with_labels(&["cat::support", "urgency::2"])
            .label_added("support::inbox", december(8))
            .of_feature(PORTAL_ID),
        // Two members equally far beyond their expected time: the feature is stuck at the first, in file order.
        work_item(406, "TASK-406 as late as 201, of the same feature")
            .with_labels(&["cat::support", "Haropa"])
            .created_by_email()
            .label_added("support::answer", december(1))
            .of_feature(PORTAL_ID),
    ]
}

fn on_the_bugs_and_operations_lines() -> Vec<WorkItemWithHistory> {
    vec![
        work_item(501, "TASK-501 a bug of no other main label")
            .with_labels(&["kind::bug"])
            .label_added("bug::triage", december(14))
            .due_on(day_of_december(17)),
        work_item(502, "TASK-502 a bug that is also a development")
            .with_labels(&["kind::bug", "cat::dev", "bug::triage"])
            .label_added("dev::release", december(15)),
        work_item(503, "TASK-503 planned on the operations line")
            .with_labels(&["cat::operations"])
            .label_added("ops::planned", december(15)),
    ]
}

fn spilled_work_items() -> Vec<WorkItemWithHistory> {
    vec![
        work_item(601, "TASK-601 a main label and no other label of its line")
            .with_labels(&["cat::dev"])
            .last_touched_at(december(10))
            .of_feature(BILLING_ID),
        work_item(
            606,
            "TASK-606 the main label of three lines, of the client of the first",
        )
        .with_labels(&["cat::support", "Haropa"])
        .created_by_email(),
        work_item(607, "TASK-607 a bug that is also a specification")
            .with_labels(&["kind::bug", "cat::spec"]),
    ]
}

fn ore_work_items() -> Vec<WorkItemWithHistory> {
    vec![
        work_item(504, "TASK-504 two main labels, one not in the priority")
            .with_labels(&["cat::support", "cat::operations"])
            .label_added("ops::planned", december(14)),
        work_item(602, "TASK-602 a step label without a main label")
            .with_labels(&["dev::doing"])
            .last_touched_at(december(4)),
        work_item(603, "TASK-603 a parked label without a main label")
            .with_labels(&["waiting::client"])
            .last_touched_at(december(4)),
        work_item(604, "TASK-604 a storage label without a main label")
            .with_labels(&["support::inbox"]),
        work_item(605, "TASK-605 an exit label without a main label")
            .with_labels(&["spec::no-dev"]),
        work_item(701, "TASK-701 without label, in the largest patch")
            .in_project("acme/product/api")
            .of_feature(PORTAL_ID),
        work_item(702, "TASK-702 in the largest patch, untouched for longer")
            .in_project("acme/product/api")
            .with_labels(&["idea"])
            .last_touched_at(november(9)),
        work_item(703, "TASK-703 in a project of the deepest read group")
            .in_project("acme/product/mobile/app/android"),
        work_item(704, "TASK-704 its project path is that of a read group")
            .in_project("acme/product/mobile"),
        work_item(705, "TASK-705 in a project inside no read group").in_project("tools/scripts"),
        work_item(706, "TASK-706 in the project of a client")
            .in_project("acme/clients/haropa/portal"),
    ]
}

fn through_an_exit() -> Vec<WorkItemWithHistory> {
    vec![
        work_item(801, "TASK-801 closed through an exit after a step")
            .with_labels(&["cat::dev"])
            .label_added("dev::doing", december(9))
            .label_added("dev::dropped", december(15))
            .of_feature(BILLING_ID)
            .closed_at(december(15)),
        work_item(802, "TASK-802 still open in an exit").with_labels(&[
            "cat::dev",
            "dev::on-hold",
            "dev::dropped",
        ]),
        work_item(803, "TASK-803 closed without development")
            .with_labels(&["cat::spec", "spec::no-dev"])
            .closed_at(november(20)),
    ]
}

fn closed_on_a_line() -> Vec<WorkItemWithHistory> {
    vec![
        work_item(811, "TASK-811 released during the current sprint")
            .with_labels(&["cat::dev"])
            .label_added("dev::release", december(14))
            .of_feature(BILLING_ID)
            .planned_in(ended_sprint())
            .assigned_to(&["bob"])
            .closed_at(december(15)),
        work_item(812, "TASK-812 released after its step labels were removed")
            .with_labels(&["cat::dev"])
            .label_added("dev::doing", december(10))
            .label_removed("dev::doing", december(14))
            .label_added("dev::release", december(14))
            .label_removed("dev::release", december(16))
            .closed_at(december(16)),
        // Closed at the same instant as 811, and read after it.
        work_item(810, "TASK-810 released at the same instant as 811")
            .with_labels(&["cat::dev", "dev::test"])
            .closed_at(december(15)),
        work_item(813, "TASK-813 released on the last day of the ended sprint")
            .with_labels(&["cat::dev", "dev::release"])
            .planned_in(current_sprint())
            .closed_at(december(11)),
        work_item(814, "TASK-814 released during the iteration without title")
            .with_labels(&["cat::dev", "dev::release"])
            .planned_in(ended_iteration_without_title())
            .of_feature(PORTAL_ID)
            .closed_at(november(20)),
        work_item(815, "TASK-815 closed on the line feeding another")
            .with_labels(&["cat::spec"])
            .label_added("spec::draft", december(10))
            .closed_at(december(15)),
        work_item(816, "TASK-816 an e-mail answered, shipped by train")
            .with_labels(&["cat::support", "Haropa"])
            .created_by_email()
            .label_added("support::answer", december(10))
            .closed_at(december(14)),
        work_item(817, "TASK-817 closed after all its labels were removed")
            .label_added("cat::operations", december(2))
            .label_added("ops::doing", december(2))
            .label_removed("cat::operations", december(3))
            .label_removed("ops::doing", december(3))
            .closed_at(december(3)),
    ]
}

fn closed_in_no_rocket() -> Vec<WorkItemWithHistory> {
    vec![
        work_item(821, "TASK-821 released between the two sprints")
            .with_labels(&["cat::dev", "dev::release"])
            .closed_at(december(12)),
        work_item(822, "TASK-822 released without a closing date")
            .with_labels(&["cat::dev", "dev::release"])
            .in_state("closed"),
        work_item(823, "TASK-823 closed before it was started")
            .with_labels(&["cat::dev", "dev::backlog"])
            .closed_at(december(15)),
        work_item(824, "TASK-824 closed without ever being on a line").closed_at(december(15)),
    ]
}
