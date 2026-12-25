use factory_domain::gitlab_scope::GitlabScope;

use crate::error::ConfigError;
use crate::factory_file::GitlabFile;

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

    fn file(groups: &[&str], projects: &[&str]) -> GitlabFile {
        GitlabFile {
            groups: groups.iter().map(|path| path.to_string()).collect(),
            projects: projects.iter().map(|path| path.to_string()).collect(),
        }
    }

    #[test]
    fn full_paths_are_accepted() {
        let scope = validate_gitlab_scope(&file(&["example-group", "a/b"], &["a/b/c"])).unwrap();
        assert_eq!(scope.groups, ["example-group", "a/b"]);
        assert_eq!(scope.projects, ["a/b/c"]);
    }

    #[test]
    fn nothing_configured_is_accepted() {
        assert_eq!(
            validate_gitlab_scope(&file(&[], &[])).unwrap(),
            GitlabScope::default()
        );
    }

    #[test]
    fn slashes_at_the_ends_and_spaces_are_rejected() {
        for bad in ["/group", "group/", "my group", "", "a//b"] {
            let error = validate_gitlab_scope(&file(&[bad], &[])).unwrap_err();
            assert!(
                matches!(error, ConfigError::InvalidGitlabPath { .. }),
                "{bad}"
            );
        }
    }

    #[test]
    fn a_path_listed_twice_is_rejected() {
        let error = validate_gitlab_scope(&file(&[], &["a/b", "a/b"])).unwrap_err();
        assert!(error.to_string().contains("`a/b`"));
        assert!(error.to_string().contains("projects"));
    }
}
