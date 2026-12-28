//! The written form of a floor configuration: the JSON document that is stored and that the page edits, and the YAML text of
//! `factory.yaml`, each read and written.
//! It must not contain a check, nor file, database, GitLab or HTTP code.

pub mod document_error;
pub mod json_document;
#[cfg(test)]
mod test_refused_configuration;
pub mod yaml_document;
