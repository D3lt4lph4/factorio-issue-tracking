use factory_domain::factory::Factory;
use factory_domain::feature_source::FeatureSource;
use factory_domain::line::LineDestination;

use crate::world::task_identifier_shape::TaskIdentifierShape;

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum SetupError {
    #[error(
        "the simulator serves epics and label prefixes as features; the `parent` feature source is not supported"
    )]
    ParentFeatureSource,
    #[error("the `gitlab:` section of the configuration names no group and no project")]
    NoGitlabScope,
}

/// What the world is built from: the configuration, plus where its issues and merge requests live.
#[derive(Debug, Clone)]
pub struct SimulatedSetup {
    pub factory: Factory,
    /// The project path holding the issues of each line, by line index.
    pub line_projects: Vec<String>,
    /// The repositories whose merge requests relate to issues.
    pub repositories: Vec<String>,
    /// How to write a task identifier in a title, when a check shows what one looks like.
    pub task_identifier: Option<TaskIdentifierShape>,
}

impl SimulatedSetup {
    pub fn new(factory: Factory) -> Result<Self, SetupError> {
        if matches!(factory.feature_source, FeatureSource::Parent) {
            return Err(SetupError::ParentFeatureSource);
        }
        let scope = &factory.gitlab;
        let namespace = match (scope.groups.first(), scope.projects.first()) {
            (Some(group), _) => group.clone(),
            (None, Some(project)) => project
                .rsplit_once('/')
                .map_or(project.as_str(), |(parent, _)| parent)
                .to_string(),
            (None, None) => return Err(SetupError::NoGitlabScope),
        };
        let line_projects = factory
            .lines
            .iter()
            .enumerate()
            .map(|(index, line)| match scope.groups.first() {
                Some(group) => format!("{group}/{}", line.key),
                None => scope.projects[index % scope.projects.len()].clone(),
            })
            .collect();
        let repositories = ["repo-api", "repo-web", "repo-batch"]
            .iter()
            .map(|name| format!("{namespace}/{name}"))
            .collect();
        let task_identifier = factory
            .checks
            .iter()
            .find_map(|check| TaskIdentifierShape::from_pattern(&check.pattern));
        Ok(Self {
            factory,
            line_projects,
            repositories,
            task_identifier,
        })
    }

    /// The index of the line fed by line `line`, if it feeds one.
    pub fn fed_line(&self, line: usize) -> Option<usize> {
        match &self.factory.lines[line].destination {
            LineDestination::Feeds { line: key } => self
                .factory
                .lines
                .iter()
                .position(|other| &other.key == key),
            LineDestination::EndsAt { .. } => None,
        }
    }

    /// Whether another line feeds line `line`.
    pub fn is_fed(&self, line: usize) -> bool {
        (0..self.factory.lines.len()).any(|other| self.fed_line(other) == Some(line))
    }

    /// Whether `path` is a project holding issues or a repository.
    pub fn knows_project(&self, path: &str) -> bool {
        self.line_projects.iter().any(|project| project == path)
            || self
                .repositories
                .iter()
                .any(|repository| repository == path)
    }

    /// Whether `path` is a group holding issues: a configured group or a parent of an issue project.
    pub fn knows_group(&self, path: &str) -> bool {
        self.factory.gitlab.groups.iter().any(|group| group == path)
            || self
                .line_projects
                .iter()
                .any(|project| project.starts_with(&format!("{path}/")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::example_setup;

    #[test]
    fn projects_follow_the_groups_and_lines_of_the_configuration() {
        let setup = example_setup();
        assert_eq!(setup.line_projects[0], "example-group/functional");
        assert_eq!(setup.repositories.len(), 3);
        assert!(setup.task_identifier.is_some());
        assert_eq!(setup.fed_line(0), Some(3));
        assert_eq!(setup.fed_line(3), None);
        assert!(setup.is_fed(3));
        assert!(!setup.is_fed(0));
        assert!(setup.knows_group("example-group"));
        assert!(!setup.knows_group("other"));
        assert!(setup.knows_project("example-group/repo-web"));
    }

    #[test]
    fn a_configuration_without_scope_or_with_parent_features_is_refused() {
        let mut factory = example_setup().factory;
        factory.feature_source = FeatureSource::Parent;
        assert_eq!(
            SimulatedSetup::new(factory.clone()).unwrap_err(),
            SetupError::ParentFeatureSource
        );
        factory.feature_source = FeatureSource::Epic;
        factory.gitlab.groups.clear();
        factory.gitlab.projects.clear();
        assert_eq!(
            SimulatedSetup::new(factory).unwrap_err(),
            SetupError::NoGitlabScope
        );
    }
}
