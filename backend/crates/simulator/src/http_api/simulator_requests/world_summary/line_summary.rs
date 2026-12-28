use factory_domain::computed::floor_plan::exit_plan::ExitPlan;
use factory_domain::computed::floor_plan::line_plan::LinePlan;
use factory_domain::computed::floor_plan::step_plan::StepPlan;
use factory_domain::computed::floor_plan::storage_plan::StoragePlan;
use factory_domain::label::Label;
use serde::Serialize;

use crate::gitlab_layout::GitlabLayout;
use crate::gitlab_layout::step_address::StepAddress;
use crate::http_api::simulator_requests::world_summary::positions_in_world::PositionsInWorld;
use crate::world::issue_position::IssuePosition;

/// The issues of one line, by the label that says where they are.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LineSummary {
    pub key: String,
    /// The open issues in the storage; `None` when the line has no storage.
    #[serde(rename = "storage")]
    pub stored_label_count: Option<LabelCount>,
    /// The open issues at each step.
    #[serde(rename = "steps")]
    pub step_label_counts: Vec<LabelCount>,
    /// The issues that left by each exit, open or closed.
    #[serde(rename = "exits")]
    pub exit_label_counts: Vec<LabelCount>,
}

/// How many issues are where a label puts them.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LabelCount {
    pub label: Label,
    #[serde(rename = "work_items")]
    pub issue_count: usize,
}

impl LineSummary {
    pub(super) fn of(
        positions_in_world: &PositionsInWorld,
        gitlab_layout: &GitlabLayout,
        line_index: usize,
    ) -> Self {
        let line: &LinePlan = gitlab_layout.line_at(line_index);
        Self {
            key: line.key.clone(),
            stored_label_count: line
                .storage
                .as_ref()
                .map(|storage: &StoragePlan| LabelCount {
                    label: storage.label.clone(),
                    issue_count: positions_in_world
                        .open_issue_count_at(IssuePosition::InStorage { line_index }),
                }),
            step_label_counts: line
                .steps
                .iter()
                .enumerate()
                .map(|(step_index, step): (usize, &StepPlan)| LabelCount {
                    label: step.label.clone(),
                    issue_count: positions_in_world.open_issue_count_at(IssuePosition::AtStep(
                        StepAddress {
                            line_index,
                            step_index,
                        },
                    )),
                })
                .collect(),
            exit_label_counts: line
                .exits
                .iter()
                .enumerate()
                .map(|(exit_index, exit): (usize, &ExitPlan)| LabelCount {
                    label: exit.label.clone(),
                    issue_count: positions_in_world.issue_count_at(IssuePosition::InExit {
                        line_index,
                        exit_index,
                    }),
                })
                .collect(),
        }
    }
}
