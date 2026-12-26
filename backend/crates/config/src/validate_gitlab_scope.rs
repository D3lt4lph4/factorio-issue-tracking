use factory_domain::gitlab_scope::GitlabScope;

use crate::configuration_fault::ConfigurationFault;
use crate::configuration_place::ConfigurationPlace;
use crate::gitlab_path::is_full_gitlab_path;
use crate::placed_fault::PlacedFault;
use crate::validated::{Validated, sound_unless};
use crate::written_floor_configuration::WrittenGitlabScope;

pub fn validate_gitlab_scope(written_gitlab_scope: &WrittenGitlabScope) -> Validated<GitlabScope> {
    let group_faults: Vec<PlacedFault> = path_faults("groups", &written_gitlab_scope.groups);
    let project_faults: Vec<PlacedFault> = path_faults("projects", &written_gitlab_scope.projects);
    sound_unless([group_faults, project_faults].concat())?;
    Ok(GitlabScope {
        groups: written_gitlab_scope.groups.clone(),
        projects: written_gitlab_scope.projects.clone(),
    })
}

/// Each path is a full one, written once.
fn path_faults(section: &'static str, paths: &[String]) -> Vec<PlacedFault> {
    let mut placed_faults: Vec<PlacedFault> = vec![];
    for (index, path) in paths.iter().enumerate() {
        let path_place: ConfigurationPlace = ConfigurationPlace::section("gitlab")
            .key(section)
            .list_position(index);
        if !is_full_gitlab_path(path) {
            placed_faults.push(
                ConfigurationFault::InvalidGitlabPath {
                    section,
                    path: path.clone(),
                }
                .at(path_place),
            );
        } else if paths[..index].contains(path) {
            placed_faults.push(
                ConfigurationFault::DuplicateGitlabPath {
                    section,
                    path: path.clone(),
                }
                .at(path_place),
            );
        }
    }
    placed_faults
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_refused_configuration::RefusedConfiguration;

    fn paths(paths: &[&str]) -> Vec<String> {
        paths.iter().map(|path| path.to_string()).collect()
    }

    #[test]
    fn full_paths_are_accepted() {
        let written_gitlab_scope: WrittenGitlabScope = WrittenGitlabScope {
            groups: paths(&["example-group", "a/b"]),
            projects: paths(&["a/b/c"]),
        };
        let gitlab_scope: GitlabScope = validate_gitlab_scope(&written_gitlab_scope).unwrap();
        assert_eq!(gitlab_scope.groups, ["example-group", "a/b"]);
        assert_eq!(gitlab_scope.projects, ["a/b/c"]);
    }

    #[test]
    fn a_configuration_naming_no_group_or_project_is_accepted() {
        let written_gitlab_scope: WrittenGitlabScope = WrittenGitlabScope {
            groups: vec![],
            projects: vec![],
        };
        assert_eq!(
            validate_gitlab_scope(&written_gitlab_scope).unwrap(),
            GitlabScope::default()
        );
    }

    #[test]
    fn a_path_that_is_not_a_full_path_is_rejected() {
        for invalid_path in ["/group", "group/", "my group", "", "a//b"] {
            let written_gitlab_scope: WrittenGitlabScope = WrittenGitlabScope {
                groups: paths(&[invalid_path]),
                projects: vec![],
            };
            let configuration_fault: ConfigurationFault =
                validate_gitlab_scope(&written_gitlab_scope).only_fault();
            assert!(
                matches!(
                    configuration_fault,
                    ConfigurationFault::InvalidGitlabPath { .. }
                ),
                "{invalid_path}"
            );
        }
    }

    #[test]
    fn a_path_listed_twice_is_rejected() {
        let written_gitlab_scope: WrittenGitlabScope = WrittenGitlabScope {
            groups: vec![],
            projects: paths(&["a/b", "a/b"]),
        };
        let error_message: String = validate_gitlab_scope(&written_gitlab_scope)
            .only_fault()
            .to_string();
        assert!(error_message.contains("`a/b`"));
        assert!(error_message.contains("projects"));
    }
}
