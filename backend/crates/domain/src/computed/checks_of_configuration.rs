//! The checks on a floor configuration as written, and the domain types it is validated into.

pub mod configuration_fault;
pub mod configuration_place;
pub mod faults_of_floor_configuration;
mod gitlab_path;
pub mod placed_fault;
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
pub mod validate_floor_configuration;
mod validate_gitlab_scope;
mod validate_line;
mod validate_line_factories;
mod validate_main_label_priority;
mod validate_main_labels;
mod validate_ore;
pub mod validated;
