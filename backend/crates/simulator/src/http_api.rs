//! The HTTP side: the GitLab REST v4 paths the `factory-gitlab` client reads, plus `/simulator` for looking at and advancing the world. One file per endpoint.

pub mod gitlab;
pub mod post_advance;
pub mod simulator_router;
pub mod simulator_state;
pub mod simulator_summary;
pub mod world_summary;
