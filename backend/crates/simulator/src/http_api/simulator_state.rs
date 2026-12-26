use std::sync::{Arc, Mutex, MutexGuard};

use chrono::Utc;

use crate::gitlab_layout::GitlabLayout;
use crate::http_api::simulator_requests::world_summary::WorldSummary;
use crate::rules::advance_world::advance_world;
use crate::world::World;

/// What every handler shares: the world (locked while one request reads or changes it) and its gitlab_layout.
#[derive(Clone)]
pub struct SimulatorState {
    world: Arc<Mutex<World>>,
    pub gitlab_layout: Arc<GitlabLayout>,
}

impl SimulatorState {
    pub fn new(world: World, gitlab_layout: GitlabLayout) -> Self {
        Self {
            world: Arc::new(Mutex::new(world)),
            gitlab_layout: Arc::new(gitlab_layout),
        }
    }

    /// The world, for the caller alone until the guard is dropped.
    pub fn locked_world(&self) -> MutexGuard<'_, World> {
        self.world.lock().expect("the world lock is not poisoned")
    }

    /// Advances the world once, stamped with the real current time.
    pub fn advance_to_current_time(&self) -> WorldSummary {
        let mut world: MutexGuard<'_, World> = self.locked_world();
        advance_world(&mut world, &self.gitlab_layout, Utc::now());
        WorldSummary::of(&world, &self.gitlab_layout)
    }
}
