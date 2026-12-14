//! What is wrong with an item at its step: several step labels, failed checks, missing merge request or reviewer, no date.

use factory_domain::merge_request::MergeRequest;
use factory_domain::step::{Step, StepRequirement};
use factory_domain::work_item::WorkItem;
use serde::Serialize;
use ts_rs::TS;

use crate::compiled_checks::CompiledChecks;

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
    /// The line names a category label and the item does not carry it.
    NoCategory {
        label: String,
    },
}

impl ItemWarning {
    /// Whether the warning is about a required merge request or reviewer.
    pub fn is_missing_requirement(&self) -> bool {
        matches!(self, Self::NoMergeRequest | Self::NoReviewer { .. })
    }
}

/// `merge_requests` are the item's merge requests that count (see `floor_snapshot`).
pub fn item_warnings(
    item: &WorkItem,
    step: &Step,
    line_key: &str,
    several_steps: bool,
    checks: &CompiledChecks,
    merge_requests: &[&MergeRequest],
) -> Vec<ItemWarning> {
    let mut warnings = Vec::new();
    if several_steps {
        warnings.push(ItemWarning::SeveralSteps);
    }
    warnings.extend(
        checks
            .failed_by(line_key, item)
            .map(|check| ItemWarning::CheckFailed {
                check: check.to_string(),
            }),
    );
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
    if item.due_date.is_none() && item.iteration.is_none() {
        warnings.push(ItemWarning::NoDueDate);
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{check, merge_request, review_step, step, work_item};
    use factory_domain::iteration::Iteration;

    fn no_checks() -> CompiledChecks {
        CompiledChecks::new(&[])
    }

    #[test]
    fn nothing_wrong() {
        let item = work_item(1, &[]);
        assert!(
            item_warnings(
                &item,
                &step("dev::doing", 1, 1.0),
                "dev",
                false,
                &no_checks(),
                &[]
            )
            .is_empty()
        );
    }

    #[test]
    fn several_steps_and_failed_checks() {
        let item = work_item(1, &[]);
        let checks =
            CompiledChecks::new(&[check("Task", "all", "TASK"), check("Bug ref", "bugs", "ZD")]);
        assert_eq!(
            item_warnings(
                &item,
                &step("dev::doing", 1, 1.0),
                "dev",
                true,
                &checks,
                &[]
            ),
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
        let item = work_item(1, &[]);
        assert_eq!(
            item_warnings(
                &item,
                &review_step("dev::review", 1, 1.0),
                "dev",
                false,
                &no_checks(),
                &[]
            ),
            vec![ItemWarning::NoMergeRequest]
        );
        assert!(
            item_warnings(
                &item,
                &step("dev::doing", 1, 1.0),
                "dev",
                false,
                &no_checks(),
                &[]
            )
            .is_empty()
        );
    }

    #[test]
    fn several_merge_requests_with_one_lacking_a_reviewer() {
        let item = work_item(1, &[]);
        let api = merge_request(10, 1, "api", &["ak"]);
        let connectors = merge_request(11, 1, "connectors", &[]);
        assert_eq!(
            item_warnings(
                &item,
                &review_step("dev::review", 1, 1.0),
                "dev",
                false,
                &no_checks(),
                &[&api, &connectors]
            ),
            vec![ItemWarning::NoReviewer {
                repository: "connectors".to_string()
            }]
        );
    }

    #[test]
    fn reviewer_only_requirement_without_merge_request_warns_nothing() {
        let item = work_item(1, &[]);
        let mut only_reviewer = step("dev::review", 1, 1.0);
        only_reviewer.requires = vec![StepRequirement::Reviewer];
        assert!(item_warnings(&item, &only_reviewer, "dev", false, &no_checks(), &[]).is_empty());
    }

    #[test]
    fn no_due_date_unless_an_iteration() {
        let mut item = work_item(1, &[]);
        item.due_date = None;
        let doing = step("dev::doing", 1, 1.0);
        assert_eq!(
            item_warnings(&item, &doing, "dev", false, &no_checks(), &[]),
            vec![ItemWarning::NoDueDate]
        );
        item.iteration = Some(Iteration {
            title: "Sprint 1".to_string(),
            start_date: None,
            due_date: None,
        });
        assert!(item_warnings(&item, &doing, "dev", false, &no_checks(), &[]).is_empty());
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
