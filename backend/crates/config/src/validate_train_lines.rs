use factory_domain::line::{Line, LineDestination, Shipping};

use crate::configuration_fault::ConfigurationFault;
use crate::configuration_place::ConfigurationPlace;
use crate::validated::{Validated, sound_unless};

/// A line shipping by train is drawn as a column, which no other line can join: nothing feeds it.
pub fn validate_train_lines(lines: &[Line]) -> Validated<()> {
    let mut placed_faults = vec![];
    for feeder_line in lines {
        if let LineDestination::Feeds {
            line: target_line_key,
        } = &feeder_line.destination
            && lines
                .iter()
                .any(|line| &line.key == target_line_key && line.ships_by == Shipping::Train)
        {
            let feeder_place = ConfigurationPlace::line(&feeder_line.key);
            placed_faults.push(
                ConfigurationFault::TrainLineIsFed {
                    line_key: target_line_key.clone(),
                    feeder_line_key: feeder_line.key.clone(),
                }
                .at(feeder_place.key("feeds")),
            );
        }
    }
    sound_unless(placed_faults)
}
