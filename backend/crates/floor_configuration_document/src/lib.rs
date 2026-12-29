//! The written form of a floor configuration: the JSON document that is stored and that the page edits, and the YAML text of
//! `factory.yaml`, each read and written. Reading gives the `FloorConfiguration` of the domain, or says where the text is not one.
//! It must not contain a check, nor file, database, GitLab or HTTP code.

pub mod document_error;
mod floor_configuration_of_written;
pub mod json_document;
#[cfg(test)]
mod test_refused_configuration;
mod written_as_word;
pub mod written_floor_configuration;
pub mod written_of_floor_configuration;
pub mod yaml_document;
