use factory_domain::line::{Line, LineDestination, Shipping};

use crate::error::ConfigError;

/// A line shipping by train is drawn as a column, which no other line can join: nothing feeds it.
pub fn validate_train_lines(lines: &[Line]) -> Result<(), ConfigError> {
    for feeder_line in lines {
        if let LineDestination::Feeds {
            line: target_line_key,
        } = &feeder_line.destination
            && lines
                .iter()
                .any(|line| &line.key == target_line_key && line.ships_by == Shipping::Train)
        {
            return Err(ConfigError::TrainLineIsFed {
                line_key: target_line_key.clone(),
                feeder_line_key: feeder_line.key.clone(),
            });
        }
    }
    Ok(())
}
