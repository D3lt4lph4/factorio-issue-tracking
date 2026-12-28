use crate::computed::checks_of_configuration::placed_fault::PlacedFault;

/// A part of the configuration after its checks: the sound part, or every fault found in it (at least one).
pub type Validated<T> = Result<T, Vec<PlacedFault>>;

pub fn sound_unless(placed_faults: Vec<PlacedFault>) -> Validated<()> {
    if placed_faults.is_empty() {
        Ok(())
    } else {
        Err(placed_faults)
    }
}

/// The faults found in the part; none when it is sound.
pub fn faults_of<T>(validated_part: &Validated<T>) -> Vec<PlacedFault> {
    match validated_part {
        Ok(_) => vec![],
        Err(placed_faults) => placed_faults.clone(),
    }
}

/// All the parts when each is sound, otherwise the faults of every one.
pub fn all_sound<T>(validated_parts: impl IntoIterator<Item = Validated<T>>) -> Validated<Vec<T>> {
    let validated_parts: Vec<Validated<T>> = validated_parts.into_iter().collect();
    sound_unless(validated_parts.iter().flat_map(faults_of).collect())?;
    validated_parts.into_iter().collect()
}
