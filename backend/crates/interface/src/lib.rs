//! The doors of the issue factory: `http/`, what answers a request, and `jobs/`, what runs without one.
//! It must not contain business logic, SQL or GitLab calls: a route or a job calls a command, a query or a process of
//! `factory-application`.

pub mod http;
pub mod jobs;
