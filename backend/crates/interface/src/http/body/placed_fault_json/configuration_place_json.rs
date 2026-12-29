use factory_domain::computed::checks_of_configuration::configuration_place::{
    ConfigurationPlace, PathPart,
};
use serde::Serialize;

/// A place in a configuration, sent as the list of its keys and positions.
#[derive(Debug, Serialize)]
pub struct ConfigurationPlaceJson(Vec<PathPartJson>);

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum PathPartJson {
    Key(String),
    /// Counted from 0.
    ListPosition(usize),
}

impl From<ConfigurationPlace> for ConfigurationPlaceJson {
    fn from(configuration_place: ConfigurationPlace) -> Self {
        Self(
            configuration_place
                .into_path_parts()
                .into_iter()
                .map(PathPartJson::from)
                .collect(),
        )
    }
}

impl From<PathPart> for PathPartJson {
    fn from(path_part: PathPart) -> Self {
        match path_part {
            PathPart::Key(key) => Self::Key(key),
            PathPart::ListPosition(list_position) => Self::ListPosition(list_position),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_is_served_as_the_list_of_its_keys_and_positions() {
        let configuration_place: ConfigurationPlace = ConfigurationPlace::line("development")
            .key("steps")
            .list_position(1)
            .key("place_count");
        assert_eq!(
            serde_json::to_string(&ConfigurationPlaceJson::from(configuration_place)).unwrap(),
            r#"["lines","development","steps",1,"place_count"]"#
        );
    }
}
