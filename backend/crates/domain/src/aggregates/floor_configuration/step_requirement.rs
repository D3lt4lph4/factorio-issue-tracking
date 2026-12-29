/// Something a work item must have to be in a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepRequirement {
    MergeRequest,
    Reviewer,
}
