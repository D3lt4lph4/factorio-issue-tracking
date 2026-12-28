//! How the configured floor is laid out in the simulated GitLab.

pub mod simulated_line;
pub mod step_address;
pub mod task_identifier_shape;

use factory_domain::aggregates::floor_configuration::check::Check;
use factory_domain::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use factory_domain::computed::floor_plan::FloorPlan;
use factory_domain::computed::floor_plan::feature_source_plan::FeatureSourcePlan;
use factory_domain::computed::floor_plan::line_plan::LinePlan;
use factory_domain::computed::floor_plan::step_plan::StepPlan;

use crate::gitlab_layout::simulated_line::SimulatedLine;
use crate::gitlab_layout::step_address::StepAddress;
use crate::gitlab_layout::task_identifier_shape::TaskIdentifierShape;

const REPOSITORY_NAMES: [&str; 3] = ["repo-api", "repo-web", "repo-batch"];

/// Which project holds the issues of each line, which repositories have merge requests, how features and tasks are told.
/// It never changes while the simulator runs.
#[derive(Debug, Clone)]
pub struct GitlabLayout {
    /// In file order: the index of a line is its place in this list.
    pub simulated_lines: Vec<SimulatedLine>,
    /// The configured groups.
    pub group_paths: Vec<String>,
    /// The repositories whose merge requests relate to issues.
    pub repository_paths: Vec<String>,
    pub feature_source: FeatureSourcePlan,
    /// How to write a task identifier in a title, when a check shows what one looks like.
    pub task_identifier_shape: Option<TaskIdentifierShape>,
}

/// Why a configuration cannot be simulated.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum GitlabLayoutError {
    #[error(
        "the simulator serves epics and label prefixes as features; the `parent` feature source is not supported"
    )]
    ParentFeatureSource,
    #[error("the `gitlab:` section of the configuration names no group and no project")]
    NoGitlabScope,
}

impl GitlabLayout {
    pub fn new(floor_configuration: &FloorPlan) -> Result<Self, GitlabLayoutError> {
        if matches!(
            floor_configuration.feature_source,
            FeatureSourcePlan::Parent
        ) {
            return Err(GitlabLayoutError::ParentFeatureSource);
        }
        let namespace_path: &str =
            namespace_path(&floor_configuration.gitlab).ok_or(GitlabLayoutError::NoGitlabScope)?;
        Ok(Self {
            simulated_lines: SimulatedLine::all_of(floor_configuration),
            group_paths: floor_configuration.gitlab.groups.clone(),
            repository_paths: REPOSITORY_NAMES
                .map(|repository_name: &str| format!("{namespace_path}/{repository_name}"))
                .to_vec(),
            feature_source: floor_configuration.feature_source.clone(),
            task_identifier_shape: floor_configuration
                .checks
                .iter()
                .find_map(|check: &Check| TaskIdentifierShape::from_pattern(&check.pattern)),
        })
    }

    /// The lines in file order.
    pub fn lines(&self) -> impl DoubleEndedIterator<Item = &LinePlan> + ExactSizeIterator {
        self.simulated_lines
            .iter()
            .map(|simulated_line: &SimulatedLine| &simulated_line.line)
    }

    pub fn line_at(&self, line_index: usize) -> &LinePlan {
        &self.simulated_lines[line_index].line
    }

    pub fn step_at(&self, step_address: StepAddress) -> &StepPlan {
        &self.line_at(step_address.line_index).steps[step_address.step_index]
    }

    /// Whether another line feeds this one.
    pub fn is_fed(&self, line_index: usize) -> bool {
        self.simulated_lines
            .iter()
            .any(|simulated_line: &SimulatedLine| simulated_line.fed_line_index == Some(line_index))
    }

    /// Whether the path is that of a project holding issues or of a repository.
    pub fn knows_project(&self, project_path: &str) -> bool {
        self.simulated_lines
            .iter()
            .map(|simulated_line: &SimulatedLine| &simulated_line.project_path)
            .chain(&self.repository_paths)
            .any(|known_path: &String| known_path == project_path)
    }

    /// Whether the path is that of a group holding issues: a configured group or a parent of an issue project.
    pub fn knows_group(&self, group_path: &str) -> bool {
        let path_prefix: String = format!("{group_path}/");
        self.group_paths
            .iter()
            .any(|known_path: &String| known_path == group_path)
            || self
                .simulated_lines
                .iter()
                .any(|simulated_line: &SimulatedLine| {
                    simulated_line.project_path.starts_with(&path_prefix)
                })
    }
}

/// Where the repositories are: the first configured group or, without a group, the parent of the first project.
/// `None` when the configuration names neither.
fn namespace_path(gitlab_scope: &GitlabScope) -> Option<&str> {
    if let Some(group_path) = gitlab_scope.groups.first() {
        return Some(group_path);
    }
    let project_path: &String = gitlab_scope.projects.first()?;
    match project_path.rsplit_once('/') {
        Some((parent_path, _)) => Some(parent_path),
        None => Some(project_path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{
        DEVELOPMENT_LINE_INDEX, FUNCTIONAL_LINE_INDEX, example_floor_configuration, example_layout,
    };

    #[test]
    fn each_line_has_a_project_named_after_its_key_in_the_first_group() {
        let project_paths: Vec<String> = example_layout()
            .simulated_lines
            .into_iter()
            .map(|simulated_line: SimulatedLine| simulated_line.project_path)
            .collect();
        assert_eq!(
            project_paths,
            [
                "example-group/functional",
                "example-group/bugs",
                "example-group/technical",
                "example-group/development"
            ]
        );
    }

    #[test]
    fn without_a_group_the_lines_share_the_configured_projects() {
        let mut floor_configuration: FloorPlan = example_floor_configuration();
        floor_configuration.gitlab.groups.clear();
        floor_configuration.gitlab.projects = vec!["acme/app".to_string(), "acme/site".to_string()];
        let project_paths: Vec<String> = GitlabLayout::new(&floor_configuration)
            .unwrap()
            .simulated_lines
            .into_iter()
            .map(|simulated_line: SimulatedLine| simulated_line.project_path)
            .collect();
        assert_eq!(
            project_paths,
            ["acme/app", "acme/site", "acme/app", "acme/site"]
        );
    }

    #[test]
    fn a_feeding_line_knows_the_line_it_feeds() {
        let simulated_lines: Vec<SimulatedLine> = example_layout().simulated_lines;
        assert_eq!(
            simulated_lines[FUNCTIONAL_LINE_INDEX].fed_line_index,
            Some(DEVELOPMENT_LINE_INDEX)
        );
    }

    #[test]
    fn a_line_that_ends_feeds_no_line() {
        let simulated_lines: Vec<SimulatedLine> = example_layout().simulated_lines;
        assert_eq!(simulated_lines[DEVELOPMENT_LINE_INDEX].fed_line_index, None);
    }

    #[test]
    fn only_a_line_that_another_feeds_is_fed() {
        assert!(example_layout().is_fed(DEVELOPMENT_LINE_INDEX));
        assert!(!example_layout().is_fed(FUNCTIONAL_LINE_INDEX));
    }

    #[test]
    fn a_configured_group_is_known() {
        assert!(example_layout().knows_group("example-group"));
    }

    #[test]
    fn a_group_that_is_not_configured_is_unknown() {
        assert!(!example_layout().knows_group("other-group"));
    }

    #[test]
    fn a_repository_is_a_known_project() {
        assert!(example_layout().knows_project("example-group/repo-web"));
    }

    #[test]
    fn a_project_that_is_neither_of_a_line_nor_a_repository_is_unknown() {
        assert!(!example_layout().knows_project("example-group/other"));
    }

    #[test]
    fn features_told_by_a_parent_are_refused() {
        let mut floor_configuration: FloorPlan = example_floor_configuration();
        floor_configuration.feature_source = FeatureSourcePlan::Parent;
        assert_eq!(
            GitlabLayout::new(&floor_configuration).unwrap_err(),
            GitlabLayoutError::ParentFeatureSource
        );
    }

    #[test]
    fn a_configuration_without_group_or_project_is_refused() {
        let mut floor_configuration: FloorPlan = example_floor_configuration();
        floor_configuration.gitlab.groups.clear();
        floor_configuration.gitlab.projects.clear();
        assert_eq!(
            GitlabLayout::new(&floor_configuration).unwrap_err(),
            GitlabLayoutError::NoGitlabScope
        );
    }
}
