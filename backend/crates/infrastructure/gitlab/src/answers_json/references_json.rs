use serde::Deserialize;

/// How GitLab refers to an issue or a merge request from anywhere.
#[derive(Debug, Deserialize)]
pub(crate) struct ReferencesJson {
    /// `group/project#12` for an issue, `group/project!12` for a merge request.
    full: String,
}

impl ReferencesJson {
    /// The project path before the mark: `group/project`.
    pub(crate) fn project_path(&self) -> &str {
        self.full
            .rsplit_once(['#', '!'])
            .map_or(self.full.as_str(), |(project_path, _): (&str, &str)| {
                project_path
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_project_path_is_what_stands_before_the_mark() {
        for full in ["group/sub/project#12", "group/sub/project!12"] {
            let references_json: ReferencesJson = ReferencesJson {
                full: full.to_string(),
            };
            assert_eq!(references_json.project_path(), "group/sub/project");
        }
    }
}
