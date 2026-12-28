use std::fmt;

use serde::Serialize;

/// Where in a written configuration something stands: the keys and list positions leading to it from the top, with the
/// keys of `factory.yaml`. For example `["lines", "development", "steps", 1, "place_count"]`; the empty list is the whole
/// configuration.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ConfigurationPlace(Vec<PathPart>);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum PathPart {
    Key(String),
    /// Counted from 0.
    ListPosition(usize),
}

impl ConfigurationPlace {
    pub fn whole_configuration() -> Self {
        Self::default()
    }

    /// For example the section `factories`.
    pub fn section(section_key: &str) -> Self {
        Self::whole_configuration().key(section_key)
    }

    pub fn line(line_key: &str) -> Self {
        Self::section("lines").key(line_key)
    }

    /// The place under this key of the place.
    pub fn key(mut self, key: &str) -> Self {
        self.0.push(PathPart::Key(key.to_string()));
        self
    }

    /// The place at this position of the list that the place is.
    pub fn list_position(mut self, list_position: usize) -> Self {
        self.0.push(PathPart::ListPosition(list_position));
        self
    }
}

/// As in the log, for example `lines.development.steps[1].place_count`.
impl fmt::Display for ConfigurationPlace {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_empty() {
            return formatter.write_str("the whole configuration");
        }
        for (depth, path_part) in self.0.iter().enumerate() {
            match path_part {
                PathPart::Key(key) if depth == 0 => write!(formatter, "{key}")?,
                PathPart::Key(key) => write!(formatter, ".{key}")?,
                PathPart::ListPosition(list_position) => write!(formatter, "[{list_position}]")?,
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn places_of_second_step() -> ConfigurationPlace {
        ConfigurationPlace::line("development")
            .key("steps")
            .list_position(1)
            .key("place_count")
    }

    #[test]
    fn a_place_is_served_as_the_list_of_its_keys_and_positions() {
        assert_eq!(
            serde_json::to_string(&places_of_second_step()).unwrap(),
            r#"["lines","development","steps",1,"place_count"]"#
        );
    }

    #[test]
    fn a_place_is_logged_as_a_path() {
        assert_eq!(
            places_of_second_step().to_string(),
            "lines.development.steps[1].place_count"
        );
    }
}
