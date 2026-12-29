use factory_domain::computed::floor_plan::zone::Zone;
use serde::Serialize;
use ts_rs::TS;

/// A cell of the grid laid over the floor, in which one factory stands. It is written as in a spreadsheet: letters
/// for the column (A, B, ... Z, AA, AB, ...), then a number for the row, for example `B2`.
#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "Zone")]
pub struct ZoneJson {
    /// Counted from 1 at the left: 1 is written `A`, 27 is written `AA`.
    pub column_number: u32,
    /// Counted from 1 at the top.
    pub row_number: u32,
}

impl From<Zone> for ZoneJson {
    fn from(zone: Zone) -> Self {
        let Zone {
            column_number,
            row_number,
        }: Zone = zone;
        Self {
            column_number,
            row_number,
        }
    }
}
