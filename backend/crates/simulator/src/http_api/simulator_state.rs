use std::sync::{Arc, Mutex};

use crate::world::simulated_setup::SimulatedSetup;
use crate::world::world_state::World;

/// What every handler shares: the world (locked while one request reads or changes it) and its setup.
#[derive(Clone)]
pub struct SimulatorState {
    pub world: Arc<Mutex<World>>,
    pub setup: Arc<SimulatedSetup>,
}

impl SimulatorState {
    pub fn new(world: World, setup: SimulatedSetup) -> Self {
        Self {
            world: Arc::new(Mutex::new(world)),
            setup: Arc::new(setup),
        }
    }
}
