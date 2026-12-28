use crate::computed::checks_of_configuration::placed_fault::PlacedFault;

/// Every fault the checks found in a floor configuration, at least one, as one refusal.
#[derive(Debug, thiserror::Error)]
#[error("{}", every_message(.0))]
pub struct FaultsOfFloorConfiguration(pub Vec<PlacedFault>);

/// The message of the only fault, or the messages of all of them, one per line.
fn every_message(placed_faults: &[PlacedFault]) -> String {
    if let [placed_fault] = placed_faults {
        return placed_fault.configuration_fault.to_string();
    }
    let message_lines: String = placed_faults
        .iter()
        .map(|placed_fault: &PlacedFault| format!("\n- {}", placed_fault.configuration_fault))
        .collect();
    format!(
        "the configuration has {} faults:{message_lines}",
        placed_faults.len()
    )
}
