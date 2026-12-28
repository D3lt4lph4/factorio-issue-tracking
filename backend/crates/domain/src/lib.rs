//! The vocabulary of the issue factory (line, step, work item, feature, ...) as plain types, the checks a floor configuration
//! must pass, and the pure calculations on both: where each work item is on the floor, belts, stations and storages, time in
//! step, warnings, deadline statuses, feature progress and releases, assembled into one floor snapshot.
//! It must not contain I/O of any kind (no file, database, network or clock: the current time is a parameter), and may depend
//! on no other crate of the issue factory.

pub mod aggregates;
pub mod computed;
pub mod label;

#[cfg(test)]
mod test_fixtures;
#[cfg(test)]
mod test_model_answers;
