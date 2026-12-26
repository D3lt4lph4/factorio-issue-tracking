//! The configuration of the floor: as written (in `factory.yaml`, or in the stored document the page edits), its checks, and the
//! domain types it is validated into; the only way a configuration enters the program.
//! It must not contain database, GitLab or HTTP code, nor any flow calculation.

mod categories_moved_to_main_labels;
mod config_error;
mod configuration_fault;
mod configuration_place;
mod document_converted_to_this_version;
mod earlier_keys_renamed;
mod flows_moved_to_factories;
mod gitlab_path;
mod load_floor_configuration;
mod placed_fault;
mod renamed_key;
mod stored_document;
#[cfg(test)]
mod test_factory;
#[cfg(test)]
mod test_line;
#[cfg(test)]
mod test_refused_configuration;
mod validate_checks;
mod validate_clients;
mod validate_drawing_limits;
mod validate_factories;
mod validate_feature_source;
mod validate_feeds;
mod validate_floor_configuration;
mod validate_gitlab_scope;
mod validate_line;
mod validate_line_factories;
mod validate_main_label_priority;
mod validate_main_labels;
mod validate_ore;
mod validated;
mod written_floor_configuration;

pub use config_error::ConfigError;
pub use configuration_fault::ConfigurationFault;
pub use configuration_place::ConfigurationPlace;
pub use document_converted_to_this_version::document_converted_to_this_version;
pub use load_floor_configuration::{
    load_floor_configuration, load_written_floor_configuration, parse_floor_configuration,
};
pub use placed_fault::PlacedFault;
pub use stored_document::{
    StoredDocumentError, document_of, written_in_document, yaml_of_document,
};
pub use validate_floor_configuration::validate_floor_configuration;
pub use validated::Validated;
pub use written_floor_configuration::*;
