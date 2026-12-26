use std::fmt;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A GitLab label, by its whole name as GitLab shows it, for example `dev::review`. It says where a work item is (at a
/// step, in an exit, a storage or a parked tank), which line holds it (its main label), which client it is for, or its
/// priority. Two labels are the same when their names are, capitals included.
#[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Label(String);

impl Label {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// GitLab has no label without a name, so no work item can carry a blank one.
    pub fn is_blank(&self) -> bool {
        self.0.trim().is_empty()
    }

    /// What follows `label_prefix` in the name: `1` in `priority::1` for `priority::`; `None` when the name does not
    /// start with it.
    pub fn after_prefix(&self, label_prefix: &str) -> Option<&str> {
        self.0.strip_prefix(label_prefix)
    }
}

impl From<String> for Label {
    fn from(label_name: String) -> Self {
        Self(label_name)
    }
}

impl From<&str> for Label {
    fn from(label_name: &str) -> Self {
        Self(label_name.to_string())
    }
}

impl fmt::Display for Label {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Quoted, as a text is.
impl fmt::Debug for Label {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, formatter)
    }
}

/// The front end reads a label as the plain string it is in the JSON, so no type of its own is generated for it.
impl TS for Label {
    type WithoutGenerics = Self;
    type OptionInnerType = Self;

    fn name(_: &ts_rs::Config) -> String {
        "string".to_string()
    }

    fn inline(ts_config: &ts_rs::Config) -> String {
        Self::name(ts_config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_that_is_empty_or_of_spaces_only_is_blank() {
        for blank_name in ["", "  "] {
            assert!(Label::from(blank_name).is_blank(), "{blank_name:?}");
        }
    }

    #[test]
    fn a_label_with_a_text_is_not_blank() {
        assert!(!Label::from("dev::doing").is_blank());
    }

    #[test]
    fn what_follows_its_prefix_is_read_from_a_label() {
        let priority_label: Label = Label::from("priority::1");
        assert_eq!(priority_label.after_prefix("priority::"), Some("1"));
    }

    #[test]
    fn nothing_is_read_from_a_label_after_a_prefix_it_does_not_have() {
        let priority_label: Label = Label::from("priority::1");
        assert_eq!(priority_label.after_prefix("feature::"), None);
    }
}
