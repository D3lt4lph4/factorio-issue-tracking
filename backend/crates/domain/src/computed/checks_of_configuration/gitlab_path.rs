/// Whether the text is the full path of a GitLab group or project: `name/name/...`, without spaces, empty part, leading or
/// trailing slash. Whether GitLab holds such a group or project is not known here.
pub fn is_full_gitlab_path(path: &str) -> bool {
    !path.chars().any(char::is_whitespace) && !path.split('/').any(str::is_empty)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_separated_by_single_slashes_are_a_full_path() {
        for full_path in ["example-group", "a/b", "a/b/c"] {
            assert!(is_full_gitlab_path(full_path), "{full_path}");
        }
    }

    #[test]
    fn a_text_with_a_space_or_an_empty_part_is_not_a_full_path() {
        for other_text in ["", " ", "/a", "a/", "a//b", "my group", "a/b "] {
            assert!(!is_full_gitlab_path(other_text), "{other_text:?}");
        }
    }
}
