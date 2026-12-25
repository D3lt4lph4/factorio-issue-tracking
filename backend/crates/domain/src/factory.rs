use serde::Serialize;
use ts_rs::TS;

use crate::zone::Zone;

/// One walled factory of the floor, holding the lines that name it, for example `From clients`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Factory {
    /// Shown on the floor; it is also the key of the factory: no two factories have the same.
    pub name: String,
    /// Where on the floor the factory stands; no two factories stand in the same.
    pub zone: Zone,
}
