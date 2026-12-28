//! What is wrong with an item at its step: several step labels, failed checks, missing merge request or reviewer, no date.

use crate::aggregates::floor_configuration::step_requirement::StepRequirement;
use crate::aggregates::synced_work_item::merge_request::MergeRequest;
use crate::aggregates::synced_work_item::work_item::WorkItem;
use crate::computed::floor_plan::line_plan::Line;
use crate::computed::floor_plan::step_plan::Step;
use serde::Serialize;
use ts_rs::TS;

use crate::computed::declared_rules_on_texts::CompiledChecks;
use crate::computed::place_of_work_item::positioned_floor::PositionedFloor;
use crate::computed::stations::work_item_at_step::WorkItemAtStep;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum WorkItemWarning {
    /// The item carries two or more step labels.
    SeveralSteps,
    CheckFailed {
        check_name: String,
    },
    /// The step requires a merge request and the item has none.
    NoMergeRequest,
    /// The step requires a reviewer and this merge request of the item has none.
    NoReviewer {
        repository: String,
    },
    /// The item has neither a due date nor an iteration.
    NoDueDate,
}

impl WorkItemWarning {
    /// Whether the warning is about a required merge request or reviewer.
    pub fn is_missing_requirement(&self) -> bool {
        matches!(self, Self::NoMergeRequest | Self::NoReviewer { .. })
    }
}

pub fn work_item_warnings(
    positioned_floor: &PositionedFloor,
    work_item_at_step: &WorkItemAtStep,
) -> Vec<WorkItemWarning> {
    let work_item: &WorkItem = work_item_at_step.work_item_with_history.work_item;
    let merge_requests: &Vec<&MergeRequest> =
        &work_item_at_step.work_item_with_history.merge_requests;
    let line: &Line = work_item_at_step
        .step_address
        .line_in(positioned_floor.floor_configuration);
    let step: &Step = work_item_at_step
        .step_address
        .step_in(positioned_floor.floor_configuration);
    let mut warnings: Vec<WorkItemWarning> = Vec::new();
    if work_item_at_step.several_steps {
        warnings.push(WorkItemWarning::SeveralSteps);
    }
    warnings.extend(failed_check_warnings(
        &positioned_floor.compiled_checks,
        &line.key,
        work_item,
    ));
    if step.requires.contains(&StepRequirement::MergeRequest) && merge_requests.is_empty() {
        warnings.push(WorkItemWarning::NoMergeRequest);
    }
    if step.requires.contains(&StepRequirement::Reviewer) {
        warnings.extend(
            merge_requests
                .iter()
                .filter(|merge_request: &&&MergeRequest| merge_request.reviewers.is_empty())
                .map(
                    |merge_request: &&MergeRequest| WorkItemWarning::NoReviewer {
                        repository: merge_request.repository.clone(),
                    },
                ),
        );
    }
    if work_item.due_date.is_none() && work_item.iteration.is_none() {
        warnings.push(WorkItemWarning::NoDueDate);
    }
    warnings
}

/// One warning per configured check of the line that the item fails.
pub fn failed_check_warnings(
    compiled_checks: &CompiledChecks,
    line_key: &str,
    work_item: &WorkItem,
) -> Vec<WorkItemWarning> {
    compiled_checks
        .failed_by(line_key, work_item)
        .map(|check_name: &str| WorkItemWarning::CheckFailed {
            check_name: check_name.to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aggregates::synced_work_item::merge_request::MergeRequest;
    use crate::computed::floor_plan::FloorConfiguration;
    use crate::computed::floor_plan::step_plan::Step;
    use crate::computed::place_of_work_item::work_item_with_history::WorkItemWithHistory;
    use crate::test_fixtures::*;

    /// The line `dev`, with that only step.
    fn floor_configuration_with_step(step: Step) -> FloorConfiguration {
        floor_configuration(vec![line("dev").with_step(step)])
    }

    /// The only step requires a merge request and a reviewer.
    fn floor_configuration_with_review() -> FloorConfiguration {
        floor_configuration_with_step(
            step("dev::review")
                .requiring(StepRequirement::MergeRequest)
                .requiring(StepRequirement::Reviewer),
        )
    }

    /// A work item at the only step of `floor_configuration_with_step`, carrying the label of no other.
    fn at_the_only_step<'a>(work_item_with_history: &'a WorkItemWithHistory) -> WorkItemAtStep<'a> {
        at_first_step(work_item_with_history, december(8))
    }

    fn warnings_of(
        floor_configuration: &FloorConfiguration,
        work_item_at_step: &WorkItemAtStep,
    ) -> Vec<WorkItemWarning> {
        work_item_warnings(
            &PositionedFloor::new(floor_configuration, vec![], &everything_until(december(11))),
            work_item_at_step,
        )
    }

    /// The warnings of a work item without history at the only step.
    fn warnings_of_work_item(
        floor_configuration: &FloorConfiguration,
        work_item: &WorkItem,
    ) -> Vec<WorkItemWarning> {
        warnings_of(
            floor_configuration,
            &at_the_only_step(&without_history(work_item)),
        )
    }

    #[test]
    fn a_work_item_with_nothing_wrong_has_no_warning() {
        let floor_configuration: FloorConfiguration =
            floor_configuration_with_step(step("dev::doing"));
        assert!(warnings_of_work_item(&floor_configuration, &any_work_item()).is_empty());
    }

    #[test]
    fn a_check_applying_to_another_line_gives_no_warning() {
        let floor_configuration: FloorConfiguration = FloorConfiguration {
            checks: vec![check("Bug ref").matching("ZD").applying_to_line("bugs")],
            ..floor_configuration_with_step(step("dev::doing"))
        };
        assert!(warnings_of_work_item(&floor_configuration, &any_work_item()).is_empty());
    }

    #[test]
    fn the_warning_about_several_steps_comes_before_those_of_the_failed_checks() {
        let floor_configuration: FloorConfiguration = FloorConfiguration {
            checks: vec![check("Task").matching("TASK")],
            ..floor_configuration_with_step(step("dev::doing"))
        };
        let work_item: WorkItem = any_work_item();
        let work_item_with_history: WorkItemWithHistory<'_> = without_history(&work_item);
        let work_item_at_step_and_others: WorkItemAtStep<'_> = WorkItemAtStep {
            several_steps: true,
            ..at_the_only_step(&work_item_with_history)
        };
        assert_eq!(
            warnings_of(&floor_configuration, &work_item_at_step_and_others),
            vec![
                WorkItemWarning::SeveralSteps,
                WorkItemWarning::CheckFailed {
                    check_name: "Task".to_string()
                }
            ]
        );
    }

    #[test]
    fn a_missing_merge_request_is_warned_about_only_where_the_step_requires_one() {
        assert_eq!(
            warnings_of_work_item(&floor_configuration_with_review(), &any_work_item()),
            vec![WorkItemWarning::NoMergeRequest]
        );
        let floor_configuration_requiring_nothing: FloorConfiguration =
            floor_configuration_with_step(step("dev::doing"));
        assert!(
            warnings_of_work_item(&floor_configuration_requiring_nothing, &any_work_item())
                .is_empty()
        );
    }

    #[test]
    fn of_several_merge_requests_only_the_one_lacking_a_reviewer_gets_a_warning() {
        let work_item: WorkItem = any_work_item();
        let reviewed_merge_request: MergeRequest = merge_request_in("api")
            .of_work_item(work_item.id)
            .reviewed_by("ak");
        let unreviewed_merge_request: MergeRequest =
            merge_request_in("connectors").of_work_item(work_item.id);
        let work_item_with_history: WorkItemWithHistory<'_> = WorkItemWithHistory {
            merge_requests: vec![&reviewed_merge_request, &unreviewed_merge_request],
            ..without_history(&work_item)
        };
        assert_eq!(
            warnings_of(
                &floor_configuration_with_review(),
                &at_the_only_step(&work_item_with_history)
            ),
            vec![WorkItemWarning::NoReviewer {
                repository: "connectors".to_string()
            }]
        );
    }

    #[test]
    fn a_step_requiring_only_a_reviewer_does_not_warn_about_a_missing_merge_request() {
        let floor_configuration: FloorConfiguration =
            floor_configuration_with_step(step("dev::review").requiring(StepRequirement::Reviewer));
        assert!(warnings_of_work_item(&floor_configuration, &any_work_item()).is_empty());
    }

    #[test]
    fn a_missing_due_date_is_warned_about_unless_the_work_item_has_an_iteration() {
        let floor_configuration: FloorConfiguration =
            floor_configuration_with_step(step("dev::doing"));
        let undated_work_item: WorkItem = any_work_item().without_due_date();
        assert_eq!(
            warnings_of_work_item(&floor_configuration, &undated_work_item),
            vec![WorkItemWarning::NoDueDate]
        );
        let planned_work_item: WorkItem = undated_work_item.planned_in(iteration());
        assert!(warnings_of_work_item(&floor_configuration, &planned_work_item).is_empty());
    }

    #[test]
    fn only_a_missing_merge_request_or_reviewer_is_a_missing_requirement() {
        assert!(WorkItemWarning::NoMergeRequest.is_missing_requirement());
        assert!(
            WorkItemWarning::NoReviewer {
                repository: "api".to_string()
            }
            .is_missing_requirement()
        );
        assert!(!WorkItemWarning::NoDueDate.is_missing_requirement());
    }
}
