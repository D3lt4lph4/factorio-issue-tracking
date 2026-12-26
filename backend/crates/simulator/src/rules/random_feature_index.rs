use crate::world::World;

/// A feature picked at random `chance_percent` times in a hundred, otherwise none.
pub fn random_feature_index(world: &mut World, chance_percent: usize) -> Option<usize> {
    if world.features.is_empty() {
        return None;
    }
    let is_in_a_feature: bool = world.random.chance(chance_percent);
    if !is_in_a_feature {
        return None;
    }
    Some(world.random.below(world.features.len()))
}
