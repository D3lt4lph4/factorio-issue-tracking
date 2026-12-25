use factory_domain::gitlab_scope::GitlabScope;

use crate::error::ConfigError;
use crate::floor_configuration_file::GitlabFile;

pub fn validate_gitlab_scope(gitlab_file: &GitlabFile) -> Result<GitlabScope, ConfigError> {
    check_paths("groups", &gitlab_file.groups)?;
    check_paths("projects", &gitlab_file.projects)?;
    Ok(GitlabScope {
        groups: gitlab_file.groups.clone(),
        projects: gitlab_file.projects.clone(),
    })
}

/// A full path is `name/name/...`: no spaces, no empty part, no leading or trailing slash, no duplicate.
fn check_paths(section: &'static str, paths: &[String]) -> Result<(), ConfigError> {
    for (index, path) in paths.iter().enumerate() {
        let invalid = path.is_empty()
            || path.chars().any(char::is_whitespace)
            || path.split('/').any(str::is_empty);
        if invalid {
            return Err(ConfigError::InvalidGitlabPath {
                section,
                path: path.clone(),
            });
        }
        if paths[..index].contains(path) {
            return Err(ConfigError::DuplicateGitlabPath {
                section,
                path: path.clone(),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(paths: &[&str]) -> Vec<String> {
        paths.iter().map(|path| path.to_string()).collect()
    }

    #[test]
    fn full_paths_are_accepted() {
        let gitlab_file = GitlabFile {
            groups: paths(&["example-group", "a/b"]),
            projects: paths(&["a/b/c"]),
        };
        let gitlab_scope = validate_gitlab_scope(&gitlab_file).unwrap();
        assert_eq!(gitlab_scope.groups, ["example-group", "a/b"]);
        assert_eq!(gitlab_scope.projects, ["a/b/c"]);
    }

    #[test]
    fn a_configuration_naming_no_group_or_project_is_accepted() {
        let gitlab_file = GitlabFile {
            groups: vec![],
            projects: vec![],
        };
        assert_eq!(
            validate_gitlab_scope(&gitlab_file).unwrap(),
            GitlabScope::default()
        );
    }

    #[test]
    fn a_path_that_is_not_a_full_path_is_rejected() {
        for invalid_path in ["/group", "group/", "my group", "", "a//b"] {
            let gitlab_file = GitlabFile {
                groups: paths(&[invalid_path]),
                projects: vec![],
            };
            let config_error = validate_gitlab_scope(&gitlab_file).unwrap_err();
            assert!(
                matches!(config_error, ConfigError::InvalidGitlabPath { .. }),
                "{invalid_path}"
            );
        }
    }

    #[test]
    fn a_path_listed_twice_is_rejected() {
        let gitlab_file = GitlabFile {
            groups: vec![],
            projects: paths(&["a/b", "a/b"]),
        };
        let error_message = validate_gitlab_scope(&gitlab_file).unwrap_err().to_string();
        assert!(error_message.contains("`a/b`"));
        assert!(error_message.contains("projects"));
    }
}
