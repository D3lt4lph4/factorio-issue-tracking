//! Reads `factory.yaml` and validates it into the domain types; the only way a configuration enters the program.
//! It must not contain database, GitLab or HTTP code, nor any flow calculation.

mod error;
mod factory_file;
mod load_factory;
#[cfg(test)]
mod test_line;
mod validate_categories;
mod validate_checks;
mod validate_clients;
mod validate_feature_source;
mod validate_feeds;
mod validate_gitlab_scope;
mod validate_labels;
mod validate_line;
mod validate_train_lines;

pub use error::ConfigError;
pub use load_factory::{load_factory, parse_factory};
