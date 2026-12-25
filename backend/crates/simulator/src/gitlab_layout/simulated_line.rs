use factory_domain::factory::Factory;
use factory_domain::line::{Line, LineDestination};

/// A line of the factory, with the GitLab project holding its issues.
#[derive(Debug, Clone)]
pub struct SimulatedLine {
    pub line: Line,
    pub project_path: String,
    /// The line it feeds, by its index in file order; `None` for a line that ends.
    pub fed_line_index: Option<usize>,
}

impl SimulatedLine {
    /// The lines of the factory in file order: each in a project of its own under the first group or, without a group,
    /// spread over the configured projects, of which there is at least one.
    pub fn all_of(factory: &Factory) -> Vec<Self> {
        let gitlab_scope = &factory.gitlab;
        factory
            .lines
            .iter()
            .enumerate()
            .map(|(line_index, line)| Self {
                line: line.clone(),
                project_path: match gitlab_scope.groups.first() {
                    Some(group_path) => format!("{group_path}/{}", line.key),
                    None => {
                        let project_index = line_index % gitlab_scope.projects.len();
                        gitlab_scope.projects[project_index].clone()
                    }
                },
                fed_line_index: fed_line_index(factory, line),
            })
            .collect()
    }
}

fn fed_line_index(factory: &Factory, line: &Line) -> Option<usize> {
    match &line.destination {
        LineDestination::Feeds { line: fed_line_key } => factory
            .lines
            .iter()
            .position(|other_line| &other_line.key == fed_line_key),
        LineDestination::EndsAt { .. } => None,
    }
}
