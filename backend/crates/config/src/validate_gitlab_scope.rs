use factory_domain::gitlab_scope::GitlabScope;

use crate::configuration_fault::ConfigurationFault;
use crate::configuration_place::ConfigurationPlace;
use crate::placed_fault::PlacedFault;
use crate::validated::{Validated, sound_unless};
use crate::written_floor_configuration::WrittenGitlabScope;

pub fn validate_gitlab_scope(written_gitlab_scope: &WrittenGitlabScope) -> Validated<GitlabScope> {
    let group_faults = path_faults("groups", &written_gitlab_scope.groups);
    let project_faults = path_faults("projects", &written_gitlab_scope.projects);
    sound_unless([group_faults, project_faults].concat())?;
    Ok(GitlabScope {
        groups: written_gitlab_scope.groups.clone(),
        projects: written_gitlab_scope.projects.clone(),
    })
}

/// A full path is `name/name/...`: no spaces, no empty part, no leading or trailing slash, no duplicate.
fn path_faults(section: &'static str, paths: &[String]) -> Vec<PlacedFault> {
    let mut placed_faults = vec![];
    for (index, path) in paths.iter().enumerate() {
        let path_place = ConfigurationPlace::section("gitlab")
            .key(section)
            .list_position(index);
        let invalid = path.is_empty()
            || path.chars().any(char::is_whitespace)
            || path.split('/').any(str::is_empty);
        if invalid {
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
        let written_gitlab_scope = WrittenGitlabScope {
            groups: paths(&["example-group", "a/b"]),
            projects: paths(&["a/b/c"]),
        };
        let gitlab_scope = validate_gitlab_scope(&written_gitlab_scope).unwrap();
        assert_eq!(gitlab_scope.groups, ["example-group", "a/b"]);
        assert_eq!(gitlab_scope.projects, ["a/b/c"]);
    }

    #[test]
    fn a_configuration_naming_no_group_or_project_is_accepted() {
        let written_gitlab_scope = WrittenGitlabScope {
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
            let written_gitlab_scope = WrittenGitlabScope {
                groups: paths(&[invalid_path]),
                projects: vec![],
            };
            let configuration_fault = validate_gitlab_scope(&written_gitlab_scope).only_fault();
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
        let written_gitlab_scope = WrittenGitlabScope {
            groups: vec![],
            projects: paths(&["a/b", "a/b"]),
        };
        let error_message = validate_gitlab_scope(&written_gitlab_scope)
            .only_fault()
            .to_string();
        assert!(error_message.contains("`a/b`"));
        assert!(error_message.contains("projects"));
    }
}
