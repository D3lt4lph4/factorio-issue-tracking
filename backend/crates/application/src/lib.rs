//! The use cases of the issue factory: one command per way the state changes, one query per thing that is served, what a
//! sync run does from its start to its end, and the ports, that is what the use cases ask of the outside (the repositories,
//! GitLab, the first configuration file, the made-up work items, the clock).
//! It must not contain a rule of the product, SQL, HTTP, GitLab request details nor the written form of a configuration,
//! and may depend on `factory-domain` only; its tests also read that written form.

pub mod commands;
pub mod configuration_in_force;
pub mod perform_sync_run;
pub mod ports;
pub mod queries;
