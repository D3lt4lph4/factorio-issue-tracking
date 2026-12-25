//! What is left of a GitLab path below another one.

/// `acme/product/mobile/app` below `acme/product` is `mobile/app`; `None` when the project is not below that path.
/// Only whole path segments count: `acme/products` is not below `acme/product`. A path is not below itself.
pub fn path_below<'a>(containing_path: &str, project_path: &'a str) -> Option<&'a str> {
    project_path
        .strip_prefix(containing_path)?
        .strip_prefix('/')
}

#[cfg(test)]
mod tests {
    use super::*;

    const GROUP_PATH: &str = "acme/product";

    #[test]
    fn a_project_below_a_path_is_told_by_the_rest_of_its_path() {
        assert_eq!(
            path_below(GROUP_PATH, "acme/product/mobile/app"),
            Some("mobile/app")
        );
    }

    #[test]
    fn a_path_that_only_starts_with_the_same_letters_is_not_below() {
        assert_eq!(path_below(GROUP_PATH, "acme/products/app"), None);
    }

    #[test]
    fn a_path_is_not_below_itself() {
        assert_eq!(path_below(GROUP_PATH, GROUP_PATH), None);
    }
}
