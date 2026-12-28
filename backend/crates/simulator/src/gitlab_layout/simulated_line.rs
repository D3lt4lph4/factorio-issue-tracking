use factory_domain::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::floor_plan::line_destination::LineDestination;
use factory_domain::computed::floor_plan::line_plan::Line;

/// A line of the floor, with the GitLab project holding its issues.
#[derive(Debug, Clone)]
pub struct SimulatedLine {
    pub line: Line,
    pub project_path: String,
    /// The line it feeds, by its index in file order; `None` for a line that ends.
    pub fed_line_index: Option<usize>,
}

impl SimulatedLine {
    /// The lines of the floor in file order: each in a project of its own under the first group or, without a group,
    /// spread over the configured projects, of which there is at least one.
    pub fn all_of(floor_configuration: &FloorConfiguration) -> Vec<Self> {
        let gitlab_scope: &GitlabScope = &floor_configuration.gitlab;
        floor_configuration
            .lines
            .iter()
            .enumerate()
            .map(|(line_index, line): (usize, &Line)| Self {
                line: line.clone(),
                project_path: match gitlab_scope.groups.first() {
                    Some(group_path) => format!("{group_path}/{}", line.key),
                    None => {
                        let project_index: usize = line_index % gitlab_scope.projects.len();
                        gitlab_scope.projects[project_index].clone()
                    }
                },
                fed_line_index: fed_line_index(floor_configuration, line),
            })
            .collect()
    }
}

fn fed_line_index(floor_configuration: &FloorConfiguration, line: &Line) -> Option<usize> {
    match &line.destination {
        LineDestination::Feeds {
            line_key: fed_line_key,
        } => floor_configuration
            .lines
            .iter()
            .position(|other_line: &Line| &other_line.key == fed_line_key),
        LineDestination::EndsAt { .. } => None,
    }
}
