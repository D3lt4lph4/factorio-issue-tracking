use serde::Serialize;
use ts_rs::TS;

use crate::step::Step;
use crate::storage::Storage;

/// A process pipeline made of steps, for example functional requirements or development.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Line {
    /// The key of the line in the configuration file, for example `development`.
    pub key: String,
    pub name: String,
    /// The name of the factory the line stands in, for example `From clients`.
    pub factory_name: String,
    pub steps: Vec<Step>,
    pub exits: Vec<Exit>,
    /// Where items wait before the first step until they are started; `None` when the line has none.
    pub storage: Option<Storage>,
    /// The label every work item of this line should carry, for example `cat::dev`; `None` when the line names none.
    pub category: Option<String>,
    /// Which work items the line takes among those carrying its labels; `None` takes them all.
    pub only: Option<LineOnly>,
    /// What carries away the finished work items of a line that ends.
    pub ships_by: Shipping,
    /// The name under which the line is drawn with its neighbours of the same group, for example `From clients`; `None` for none.
    pub group: Option<String>,
    /// Which way the column of a line shipping by train runs.
    pub flows: ColumnFlow,
    /// The tanks for the work items of the line set aside, in the order of the file; empty when the line has none.
    pub parked: Vec<ParkedTank>,
    pub destination: LineDestination,
}

/// A tank beside a line for its work items set aside: kept open, to be handled later. An open work item the line
/// holds is in it when it carries this label, whatever step or storage label it also carries; an item carrying the
/// labels of two tanks of the line is in the first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ParkedTank {
    pub name: String,
    pub label: String,
}

/// Which way the column of a line shipping by train runs: down to a platform under the other lines, or up to one above them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ColumnFlow {
    #[default]
    Down,
    Up,
}

/// What carries away the finished work items at the end of a line: the rocket of its own silo, or the train that
/// stops at the platform of every line shipping by train.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Shipping {
    #[default]
    Rocket,
    Train,
}

/// A restriction of a line: lines sharing the same labels are told apart by it, and a work item goes to the first
/// line in file order that takes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LineOnly {
    /// The key of the client whose work items the line takes; `None` takes those of any client and of none.
    pub client: Option<String>,
    /// `Some(true)` takes only the work items created by e-mail, `Some(false)` only the others, `None` both.
    pub by_email: Option<bool>,
    /// `true` takes only the work items carrying no category of another line: a ticket that is also a development
    /// or a support request belongs to that line, not to this one.
    pub no_other_category: bool,
}

/// Where the items of a line go once they leave its last step.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum LineDestination {
    /// The items continue on another line, named by its key.
    Feeds { line: String },
    /// The items are finished; the text names the final state, for example `released`.
    EndsAt { state: String },
}

/// A legitimate way out of a line that is not its last step, for example closed without development.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Exit {
    pub name: String,
    pub label: String,
}
