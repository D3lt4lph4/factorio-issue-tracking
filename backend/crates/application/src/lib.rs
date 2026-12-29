//! The use cases of the issue factory: one command per way the state changes, one query per thing that is served, one
//! process per job of several commands (a sync run, the start-up), and the ports, that is what the use cases ask of the
//! outside (the repositories, GitLab,
//! the first configuration file, the made-up work items, the clock, a pause).
//! It must not contain a rule of the product, SQL, HTTP, GitLab request details nor the written form of a configuration,
//! and may depend on `factory-domain` only; its tests also read that written form.

pub mod configuration_in_force;
pub mod performed_sync_run;
pub mod ports;
pub mod started_sync_run;
pub mod sync_source;
#[cfg(test)]
mod test_saved_configuration;
pub mod use_cases;
