//! How full a station is.

use crate::computed::place_of_work_item::positioned_floor::PositionedFloor;
use crate::computed::place_of_work_item::step_address::StepAddress;
use crate::computed::stations::work_item_at_step::work_items_at_step;

/// How many items a station holds (in work and waiting) and how many places it has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StationLoad {
    pub held_work_item_count: usize,
    pub place_count: u32,
}

impl StationLoad {
    pub fn waiting_work_item_count(&self) -> usize {
        self.held_work_item_count
            .saturating_sub(self.place_count as usize)
    }

    pub fn is_bottleneck(&self) -> bool {
        let waiting_work_item_count: usize = self.waiting_work_item_count();
        waiting_work_item_count > 0 && waiting_work_item_count >= self.place_count as usize
    }
}

pub fn station_load(positioned_floor: &PositionedFloor, step_address: StepAddress) -> StationLoad {
    StationLoad {
        held_work_item_count: work_items_at_step(positioned_floor, step_address).count(),
        place_count: step_address
            .step_in(positioned_floor.floor_configuration)
            .place_count,
    }
}
