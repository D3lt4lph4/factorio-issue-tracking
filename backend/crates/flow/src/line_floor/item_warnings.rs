//! What is wrong with an item at its step: several step labels, failed checks, missing merge request or reviewer, no date.

use factory_domain::step::StepRequirement;
use factory_domain::work_item::WorkItem;
use serde::Serialize;
use ts_rs::TS;

use crate::compiled_checks::CompiledChecks;
use crate::line_floor::work_item_at_step::WorkItemAtStep;
use crate::positioned_factory::PositionedFactory;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum ItemWarning {
    /// The item carries two or more step labels.
    SeveralSteps,
    CheckFailed {
        check: String,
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

impl ItemWarning {
    /// Whether the warning is about a required merge request or reviewer.
    pub fn is_missing_requirement(&self) -> bool {
        matches!(self, Self::NoMergeRequest | Self::NoReviewer { .. })
    }
}

pub fn item_warnings(
    positioned_factory: &PositionedFactory,
    work_item_at_step: &WorkItemAtStep,
) -> Vec<ItemWarning> {
    let work_item = work_item_at_step.work_item_with_history.work_item;
    let merge_requests = &work_item_at_step.work_item_with_history.merge_requests;
    let line = work_item_at_step
        .step_address
        .line_in(positioned_factory.factory);
    let step = work_item_at_step
        .step_address
        .step_in(positioned_factory.factory);
    let mut warnings = Vec::new();
    if work_item_at_step.several_steps {
        warnings.push(ItemWarning::SeveralSteps);
    }
    warnings.extend(failed_check_warnings(
        &positioned_factory.compiled_checks,
        &line.key,
        work_item,
    ));
    if step.requires.contains(&StepRequirement::MergeRequest) && merge_requests.is_empty() {
        warnings.push(ItemWarning::NoMergeRequest);
    }
    if step.requires.contains(&StepRequirement::Reviewer) {
        warnings.extend(
            merge_requests
                .iter()
                .filter(|merge_request| merge_request.reviewers.is_empty())
                .map(|merge_request| ItemWarning::NoReviewer {
                    repository: merge_request.repository.clone(),
                }),
        );
    }
    if work_item.due_date.is_none() && work_item.iteration.is_none() {
        warnings.push(ItemWarning::NoDueDate);
    }
    warnings
}

/// One warning per configured check of the line that the item fails.
pub fn failed_check_warnings(
    compiled_checks: &CompiledChecks,
    line_key: &str,
    work_item: &WorkItem,
) -> Vec<ItemWarning> {
    compiled_checks
        .failed_by(line_key, work_item)
        .map(|check_name| ItemWarning::CheckFailed {
            check: check_name.to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::step_address::StepAddress;
    use crate::test_fixtures::{
        check, december, ends, everything_until, factory, line, merge_request, review_step, step,
        without_history, work_item,
    };
    use crate::work_item_with_history::WorkItemWithHistory;
    use factory_domain::factory::Factory;
    use factory_domain::iteration::Iteration;
    use factory_domain::step::Step;

    /// The line `dev`, with that only step.
    fn factory_with_step(step: Step) -> Factory {
        factory(vec![line("dev", vec![step], ends())])
    }

    /// A work item at the only step of `factory_with_step`, carrying the label of no other.
    fn at_the_only_step<'a>(work_item_with_history: &'a WorkItemWithHistory) -> WorkItemAtStep<'a> {
        WorkItemAtStep {
            work_item_with_history,
            step_address: StepAddress {
                line_index: 0,
                step_index: 0,
            },
            entered_at: december(8),
            several_steps: false,
        }
    }

    fn warnings_of(factory: &Factory, work_item_at_step: &WorkItemAtStep) -> Vec<ItemWarning> {
        item_warnings(
            &PositionedFactory::new(factory, vec![], &everything_until(december(11))),
            work_item_at_step,
        )
    }

    #[test]
    fn nothing_wrong() {
        let work_item = work_item(1, &[]);
        let factory = factory_with_step(step("dev::doing", 1, 1.0));
        assert!(warnings_of(&factory, &at_the_only_step(&without_history(&work_item))).is_empty());
    }

    #[test]
    fn several_steps_and_failed_checks() {
        let work_item = work_item(1, &[]);
        let mut factory = factory_with_step(step("dev::doing", 1, 1.0));
        factory.checks = vec![check("Task", "all", "TASK"), check("Bug ref", "bugs", "ZD")];
        let item_without_history = without_history(&work_item);
        let at_several_steps = WorkItemAtStep {
            several_steps: true,
            ..at_the_only_step(&item_without_history)
        };
        assert_eq!(
            warnings_of(&factory, &at_several_steps),
            vec![
                ItemWarning::SeveralSteps,
                ItemWarning::CheckFailed {
                    check: "Task".to_string()
                }
            ]
        );
    }

    #[test]
    fn missing_merge_request_only_where_required() {
        let work_item = work_item(1, &[]);
        let requiring = factory_with_step(review_step("dev::review", 1, 1.0));
        assert_eq!(
            warnings_of(&requiring, &at_the_only_step(&without_history(&work_item))),
            vec![ItemWarning::NoMergeRequest]
        );
        let not_requiring = factory_with_step(step("dev::doing", 1, 1.0));
        assert!(
            warnings_of(
                &not_requiring,
                &at_the_only_step(&without_history(&work_item))
            )
            .is_empty()
        );
    }

    #[test]
    fn several_merge_requests_with_one_lacking_a_reviewer() {
        let work_item = work_item(1, &[]);
        let api = merge_request(10, 1, "api", &["ak"]);
        let connectors = merge_request(11, 1, "connectors", &[]);
        let with_merge_requests = WorkItemWithHistory {
            merge_requests: vec![&api, &connectors],
            ..without_history(&work_item)
        };
        let factory = factory_with_step(review_step("dev::review", 1, 1.0));
        assert_eq!(
            warnings_of(&factory, &at_the_only_step(&with_merge_requests)),
            vec![ItemWarning::NoReviewer {
                repository: "connectors".to_string()
            }]
        );
    }

    #[test]
    fn reviewer_only_requirement_without_merge_request_warns_nothing() {
        let work_item = work_item(1, &[]);
        let mut only_reviewer = step("dev::review", 1, 1.0);
        only_reviewer.requires = vec![StepRequirement::Reviewer];
        let factory = factory_with_step(only_reviewer);
        assert!(warnings_of(&factory, &at_the_only_step(&without_history(&work_item))).is_empty());
    }

    #[test]
    fn no_due_date_unless_an_iteration() {
        let mut work_item = work_item(1, &[]);
        work_item.due_date = None;
        let factory = factory_with_step(step("dev::doing", 1, 1.0));
        assert_eq!(
            warnings_of(&factory, &at_the_only_step(&without_history(&work_item))),
            vec![ItemWarning::NoDueDate]
        );
        work_item.iteration = Some(Iteration {
            title: "Sprint 1".to_string(),
            start_date: None,
            due_date: None,
        });
        assert!(warnings_of(&factory, &at_the_only_step(&without_history(&work_item))).is_empty());
    }

    #[test]
    fn missing_requirement_kinds() {
        assert!(ItemWarning::NoMergeRequest.is_missing_requirement());
        assert!(
            ItemWarning::NoReviewer {
                repository: "api".to_string()
            }
            .is_missing_requirement()
        );
        assert!(!ItemWarning::NoDueDate.is_missing_requirement());
    }
}
