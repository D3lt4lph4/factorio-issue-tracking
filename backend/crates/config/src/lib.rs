//! Reads `factory.yaml` and validates it into the domain types; the only way a configuration enters the program.
//! It must not contain database, GitLab or HTTP code, nor any flow calculation.

mod error;
mod floor_configuration_file;
mod load_floor_configuration;
#[cfg(test)]
mod test_factory;
#[cfg(test)]
mod test_line;
mod validate_categories;
mod validate_checks;
mod validate_clients;
mod validate_drawable_factories;
mod validate_factories;
mod validate_feature_source;
mod validate_feeds;
mod validate_gitlab_scope;
mod validate_labels;
mod validate_line;
mod validate_line_factories;
mod validate_ore;
mod validate_train_lines;

pub use error::ConfigError;
pub use load_floor_configuration::{load_floor_configuration, parse_floor_configuration};
