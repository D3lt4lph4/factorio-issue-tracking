//! The HTTP side: the GitLab REST v4 paths the `factory-gitlab` client reads, plus `/simulator` for looking at and advancing the world.

pub mod gitlab;
pub mod simulator_requests;
pub mod simulator_router;
pub mod simulator_state;
