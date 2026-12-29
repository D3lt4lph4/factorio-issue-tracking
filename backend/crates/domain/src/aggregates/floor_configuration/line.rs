use crate::aggregates::floor_configuration::exit::Exit;
use crate::aggregates::floor_configuration::line_only::LineOnly;
use crate::aggregates::floor_configuration::parked_tank::ParkedTank;
use crate::aggregates::floor_configuration::shipping::Shipping;
use crate::aggregates::floor_configuration::step::Step;
use crate::aggregates::floor_configuration::storage::Storage;
use crate::label::Label;

/// A line as the owner writes it, with its own key.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// For example `development`.
    pub key: String,
    pub name: String,
    /// `None` when left out, which is a fault.
    pub factory_name: Option<String>,
    /// `None` when left out, which is a fault.
    pub main_label: Option<Label>,
    /// Which work items the line takes, among those carrying its main label.
    pub only: Option<LineOnly>,
    pub steps: Vec<Step>,
    pub exits: Vec<Exit>,
    pub storage: Option<Storage>,
    pub parked_tanks: Vec<ParkedTank>,
    /// The key of the line that this one feeds. A sound line either feeds another or ends.
    pub feeds: Option<String>,
    /// The name of the final state of the work items of a line that ends, for example `released`.
    pub ends_at: Option<String>,
    /// `None` when left out: a rocket, for a line that ends.
    pub ships_by: Option<Shipping>,
    pub group: Option<String>,
}
