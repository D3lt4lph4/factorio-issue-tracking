use chrono::DateTime;
use chrono::Utc;
use factory_domain::aggregates::floor_configuration::step_requirement::StepRequirement;
use factory_domain::computed::floor_plan::step_plan::StepPlan;

use crate::gitlab_layout::GitlabLayout;
use crate::gitlab_layout::step_address::StepAddress;
use crate::rules::merge_open_merge_requests::merge_open_merge_requests;
use crate::rules::open_merge_request::{NewMergeRequest, open_merge_request};
use crate::rules::starting_world::WorldBeingFilled;
use crate::world::issue::Issue;
use crate::world::issue_position::{IssueAtStep, IssuePosition, position_of};

const SECOND_MERGE_REQUEST_CHANCE_PERCENT: usize = 25;
/// Of the issues past the step requiring a merge request, how many in a hundred never had one.
const NO_MERGE_REQUEST_CHANCE_PERCENT: usize = 12;

/// An issue at or past a step requiring a merge request.
struct IssueNeedingMergeRequest {
    issue_id: i64,
    /// The first step of the line requiring a merge request.
    required_step_address: StepAddress,
    /// The step whose label the issue carries, open or closed.
    last_step_address: StepAddress,
    is_closed: bool,
}

impl WorldBeingFilled<'_> {
    /// Gives merge requests to the issues at or past a step requiring one, but for a few, to show the warnings.
    pub fn add_merge_requests(&mut self) {
        let issues_needing_merge_request: Vec<IssueNeedingMergeRequest> = self
            .world
            .issues
            .iter()
            .filter_map(|issue: &Issue| need_of_merge_request(self.gitlab_layout, issue))
            .collect();
        let mut issue_count_at_required_step: usize = 0;
        for issue_needing_merge_request in issues_needing_merge_request {
            if issue_needing_merge_request.is_still_at_required_step() {
                issue_count_at_required_step += 1;
                self.add_open_merge_requests(
                    &issue_needing_merge_request,
                    issue_count_at_required_step,
                );
            } else {
                self.add_merged_merge_requests(&issue_needing_merge_request);
            }
        }
    }

    /// `issue_rank_at_step` counts the issues at such a step from 1, this one included.
    fn add_open_merge_requests(
        &mut self,
        issue_needing_merge_request: &IssueNeedingMergeRequest,
        issue_rank_at_step: usize,
    ) {
        if lacks_merge_request(issue_rank_at_step) {
            return;
        }
        let required_step: &StepPlan = self
            .gitlab_layout
            .step_at(issue_needing_merge_request.required_step_address);
        let is_reviewer_required: bool =
            required_step.requires.contains(&StepRequirement::Reviewer);
        let has_reviewer: bool = !is_reviewer_required || !lacks_reviewer(issue_rank_at_step);
        self.open_one_or_two_merge_requests(issue_needing_merge_request, has_reviewer);
    }

    /// They are merged when the issue entered the step it is at, or was last at.
    fn add_merged_merge_requests(
        &mut self,
        issue_needing_merge_request: &IssueNeedingMergeRequest,
    ) {
        let lacks_merge_request: bool = self.world.random.chance(NO_MERGE_REQUEST_CHANCE_PERCENT);
        if lacks_merge_request {
            return;
        }
        let has_reviewer: bool = true;
        self.open_one_or_two_merge_requests(issue_needing_merge_request, has_reviewer);
        let issue_id: i64 = issue_needing_merge_request.issue_id;
        let last_step_entered_at: DateTime<Utc> = self.world.entered_step_at(
            self.gitlab_layout,
            IssueAtStep {
                issue_id,
                step_address: issue_needing_merge_request.last_step_address,
            },
        );
        merge_open_merge_requests(&mut self.world, issue_id, last_step_entered_at);
    }

    /// They are opened when the issue entered the step requiring them.
    fn open_one_or_two_merge_requests(
        &mut self,
        issue_needing_merge_request: &IssueNeedingMergeRequest,
        has_reviewer: bool,
    ) {
        let issue_id: i64 = issue_needing_merge_request.issue_id;
        let opened_at: DateTime<Utc> = self.world.entered_step_at(
            self.gitlab_layout,
            IssueAtStep {
                issue_id,
                step_address: issue_needing_merge_request.required_step_address,
            },
        );
        let new_merge_request: NewMergeRequest = NewMergeRequest {
            issue_id,
            has_reviewer,
            opened_at,
        };
        let has_second_merge_request: bool = self
            .world
            .random
            .chance(SECOND_MERGE_REQUEST_CHANCE_PERCENT);
        open_merge_request(&mut self.world, self.gitlab_layout, &new_merge_request);
        if has_second_merge_request {
            open_merge_request(&mut self.world, self.gitlab_layout, &new_merge_request);
        }
    }
}

impl IssueNeedingMergeRequest {
    fn is_still_at_required_step(&self) -> bool {
        self.last_step_address == self.required_step_address && !self.is_closed
    }
}

/// `None` for an issue at no step, on a line requiring no merge request, or before the step requiring it.
fn need_of_merge_request(
    gitlab_layout: &GitlabLayout,
    issue: &Issue,
) -> Option<IssueNeedingMergeRequest> {
    let IssuePosition::AtStep(last_step_address): IssuePosition = position_of(gitlab_layout, issue)
    else {
        return None;
    };
    let line_index: usize = last_step_address.line_index;
    let required_step_index: usize = gitlab_layout
        .line_at(line_index)
        .steps
        .iter()
        .position(|step: &StepPlan| step.requires.contains(&StepRequirement::MergeRequest))?;
    if last_step_address.step_index < required_step_index {
        return None;
    }
    Some(IssueNeedingMergeRequest {
        issue_id: issue.id,
        required_step_address: StepAddress {
            line_index,
            step_index: required_step_index,
        },
        last_step_address,
        is_closed: issue.is_closed(),
    })
}

/// The second issue at the step has no merge request, then every fourth: a queue of a few issues shows the warning.
fn lacks_merge_request(issue_rank_at_step: usize) -> bool {
    const RANK_PERIOD: usize = 4;
    const RANK_IN_PERIOD: usize = 2;
    issue_rank_at_step % RANK_PERIOD == RANK_IN_PERIOD
}

/// The first issue at the step has a merge request without a reviewer, then every third.
fn lacks_reviewer(issue_rank_at_step: usize) -> bool {
    const RANK_PERIOD: usize = 3;
    const RANK_IN_PERIOD: usize = 1;
    issue_rank_at_step % RANK_PERIOD == RANK_IN_PERIOD
}

#[cfg(test)]
mod tests {
    use crate::gitlab_layout::step_address::StepAddress;
    use crate::test_fixtures::{RELEASE_ADDRESS, REVIEW_ADDRESS, example_layout, example_world};
    use crate::world::World;
    use crate::world::merge_request::MergeRequest;

    /// The merge requests of each open issue at a step.
    fn merge_requests_by_issue_at(
        world: &World,
        step_address: StepAddress,
    ) -> Vec<Vec<&MergeRequest>> {
        world
            .open_issue_ids_at_step(&example_layout(), step_address)
            .into_iter()
            .map(|issue_id: i64| {
                world
                    .merge_requests
                    .iter()
                    .filter(|merge_request: &&MergeRequest| merge_request.issue_id == issue_id)
                    .collect()
            })
            .collect()
    }

    #[test]
    fn some_issues_in_review_have_an_open_merge_request_with_a_reviewer() {
        let world: World = example_world(&example_layout());
        assert!(
            merge_requests_by_issue_at(&world, REVIEW_ADDRESS)
                .iter()
                .flatten()
                .any(|merge_request: &&MergeRequest| !merge_request.is_merged()
                    && !merge_request.reviewers.is_empty())
        );
    }

    #[test]
    fn some_issues_in_review_have_a_merge_request_without_reviewer() {
        let world: World = example_world(&example_layout());
        assert!(
            merge_requests_by_issue_at(&world, REVIEW_ADDRESS)
                .iter()
                .flatten()
                .any(|merge_request: &&MergeRequest| merge_request.reviewers.is_empty())
        );
    }

    #[test]
    fn some_issues_in_review_have_no_merge_request() {
        let world: World = example_world(&example_layout());
        assert!(
            merge_requests_by_issue_at(&world, REVIEW_ADDRESS)
                .iter()
                .any(|merge_requests: &Vec<&MergeRequest>| merge_requests.is_empty())
        );
    }

    #[test]
    fn the_merge_requests_of_issues_past_the_review_are_merged() {
        let world: World = example_world(&example_layout());
        let merge_requests_past_review: Vec<&MergeRequest> =
            merge_requests_by_issue_at(&world, RELEASE_ADDRESS).concat();
        assert!(!merge_requests_past_review.is_empty());
        assert!(
            merge_requests_past_review
                .iter()
                .all(|merge_request: &&MergeRequest| merge_request.is_merged())
        );
    }
}
