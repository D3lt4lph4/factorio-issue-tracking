//! The document: the JSON text in which a written configuration is stored, sent by the page, and exported as YAML.

use serde_json::Deserializer;
use serde_json::de::StrRead;
use serde_path_to_error::Segment;

use factory_domain::aggregates::floor_configuration::written_floor_configuration::WrittenFloorConfiguration;
use factory_domain::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use factory_domain::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use factory_domain::computed::checks_of_configuration::placed_fault::PlacedFault;

/// The document of a written configuration, its lines and clients in the order written.
pub fn document_of(written_floor_configuration: &WrittenFloorConfiguration) -> String {
    serde_json::to_string(written_floor_configuration)
        .expect("a written configuration holds only texts, numbers, lists and text keys")
}

/// The configuration written in the document; the fault says where the document has not the shape of one.
pub fn written_in_document(document: &str) -> Result<WrittenFloorConfiguration, PlacedFault> {
    let mut deserializer: Deserializer<StrRead> = serde_json::Deserializer::from_str(document);
    let written_floor_configuration: WrittenFloorConfiguration = serde_path_to_error::deserialize(
        &mut deserializer,
    )
    .map_err(|error: serde_path_to_error::Error<serde_json::Error>| {
        unexpected_shape(error.inner()).at(place_of_path(error.path()))
    })?;
    // Nothing may follow the configuration.
    deserializer.end().map_err(|error: serde_json::Error| {
        unexpected_shape(&error).at(ConfigurationPlace::whole_configuration())
    })?;
    Ok(written_floor_configuration)
}

fn unexpected_shape(error: &serde_json::Error) -> ConfigurationFault {
    ConfigurationFault::UnexpectedShape {
        reason: error.to_string(),
    }
}

/// The document as YAML, in the form of `factory.yaml`. A document that no longer has the shape of a configuration is
/// written all the same, so that it can still be taken out.
pub fn yaml_of_document(document: &str) -> Result<String, StoredDocumentError> {
    let ordered_document: serde_yaml_ng::Value = serde_json::from_str(document)?;
    Ok(serde_yaml_ng::to_string(&ordered_document)?)
}

#[derive(Debug, thiserror::Error)]
pub enum StoredDocumentError {
    #[error("the stored configuration is not JSON: {0}")]
    NotJson(#[from] serde_json::Error),
    #[error("the stored configuration cannot be written as YAML: {0}")]
    NotWritableAsYaml(#[from] serde_yaml_ng::Error),
}

fn place_of_path(path: &serde_path_to_error::Path) -> ConfigurationPlace {
    path.iter().fold(
        ConfigurationPlace::whole_configuration(),
        |place: ConfigurationPlace, segment: &Segment| match segment {
            Segment::Seq { index } => place.list_position(*index),
            Segment::Map { key } => place.key(key),
            // The document has no enumeration, and an unknown segment names nothing.
            Segment::Enum { .. } | Segment::Unknown => place,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const REPOSITORY_FACTORY_YAML: &str = include_str!("../../../../factory.yaml");

    fn repository_configuration() -> WrittenFloorConfiguration {
        serde_yaml_ng::from_str(REPOSITORY_FACTORY_YAML).unwrap()
    }

    #[test]
    fn a_document_is_read_back_as_the_configuration_it_was_written_from() {
        let document: String = document_of(&repository_configuration());
        assert_eq!(
            written_in_document(&document).unwrap(),
            repository_configuration()
        );
    }

    #[test]
    fn a_document_keeps_the_lines_in_the_order_written() {
        let document: String = document_of(&repository_configuration());
        let line_keys: Vec<String> = written_in_document(&document)
            .unwrap()
            .lines
            .into_keys()
            .collect();
        assert_eq!(
            line_keys,
            ["functional", "technical", "bugs", "development"]
        );
    }

    #[test]
    fn the_yaml_of_a_document_is_read_back_as_the_same_configuration() {
        let yaml_text: String =
            yaml_of_document(&document_of(&repository_configuration())).unwrap();
        let written_floor_configuration: WrittenFloorConfiguration =
            serde_yaml_ng::from_str(&yaml_text).unwrap();
        assert_eq!(written_floor_configuration, repository_configuration());
    }

    #[test]
    fn the_yaml_of_a_document_leaves_out_the_keys_not_written() {
        let yaml_text: String =
            yaml_of_document(&document_of(&repository_configuration())).unwrap();
        assert!(!yaml_text.contains("null"), "{yaml_text}");
    }

    #[test]
    fn places_of_a_step_that_are_not_a_number_are_refused_at_the_places() {
        let mut document: serde_json::Value =
            serde_json::to_value(repository_configuration()).unwrap();
        document["lines"]["functional"]["steps"][0]["place_count"] = serde_json::Value::Null;
        let placed_fault: PlacedFault = written_in_document(&document.to_string()).unwrap_err();
        assert_eq!(
            placed_fault.configuration_place.to_string(),
            "lines.functional.steps[0].place_count"
        );
    }

    #[test]
    fn a_key_the_configuration_does_not_have_is_refused_naming_it() {
        // Each is a key that configurations had once: none may be passed over, nor read as another.
        let keys_no_longer_read: [(&str, &str); 6] = [
            ("/lines/functional", "category"),
            ("/lines/functional", "flows"),
            ("/lines/functional", "parked"),
            ("/lines/functional/steps/0", "places"),
            ("/features", "prefix"),
            ("/lines/bugs/only", "no_other_category"),
        ];
        for (holder_pointer, unknown_key) in keys_no_longer_read {
            let mut document: serde_json::Value =
                serde_json::to_value(repository_configuration()).unwrap();
            document["lines"]["bugs"]["only"] = serde_json::json!({ "by_email": true });
            document.pointer_mut(holder_pointer).unwrap()[unknown_key] = serde_json::Value::Null;
            let placed_fault: PlacedFault = written_in_document(&document.to_string()).unwrap_err();
            let fault_message: String = placed_fault.configuration_fault.to_string();
            assert!(
                fault_message.contains(&format!("unknown field `{unknown_key}`")),
                "{fault_message}"
            );
            let holder_place: String = holder_pointer[1..].replace("/0", "[0]").replace('/', ".");
            assert_eq!(
                placed_fault.configuration_place.to_string(),
                format!("{holder_place}.{unknown_key}")
            );
        }
    }

    #[test]
    fn a_text_that_is_not_json_is_refused_as_a_whole() {
        let placed_fault: PlacedFault = written_in_document("not JSON").unwrap_err();
        assert_eq!(
            placed_fault.configuration_place,
            ConfigurationPlace::whole_configuration()
        );
    }
}
