use std::ops::RangeInclusive;

/// A small deterministic generator (SplitMix64): the same seed gives the same sequence on every run.
#[derive(Debug, Clone)]
pub struct Random {
    state: u64,
}

impl Random {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// The shifts and multipliers are those of SplitMix64.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed_bits: u64 = self.state;
        mixed_bits = (mixed_bits ^ (mixed_bits >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed_bits = (mixed_bits ^ (mixed_bits >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed_bits ^ (mixed_bits >> 31)
    }

    /// A number from 0 up to but excluding `limit`, which is at least 1.
    pub fn below(&mut self, limit: usize) -> usize {
        assert!(limit > 0, "no number is below 0");
        (self.next_u64() % limit as u64) as usize
    }

    /// A whole number of the range, both ends included.
    pub fn whole_number_in(&mut self, range: RangeInclusive<i64>) -> i64 {
        range.start() + self.below((range.end() - range.start() + 1) as usize) as i64
    }

    /// A number from 0 (included) to 1 (excluded), made of the 53 bits a floating point number holds exactly.
    pub fn fraction(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A number of the range, with decimals.
    pub fn decimal_number_in(&mut self, range: RangeInclusive<f64>) -> f64 {
        range.start() + self.fraction() * (range.end() - range.start())
    }

    /// A whole number from 0 to 99, below a given percentage that many times in a hundred.
    pub fn percent_drawn(&mut self) -> usize {
        self.below(100)
    }

    /// True `percent` times in a hundred.
    pub fn chance(&mut self, percent: usize) -> bool {
        self.percent_drawn() < percent
    }

    /// One of the choices, of which there is at least one.
    pub fn pick<'a, T>(&mut self, choices: &'a [T]) -> &'a T {
        &choices[self.below(choices.len())]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{EXAMPLE_SEED, OTHER_SEED};

    const DRAW_COUNT: usize = 500;

    fn first_draws(seed: u64) -> Vec<u64> {
        let mut random: Random = Random::new(seed);
        (0..DRAW_COUNT).map(|_: usize| random.next_u64()).collect()
    }

    #[test]
    fn the_same_seed_gives_the_same_sequence() {
        assert_eq!(first_draws(EXAMPLE_SEED), first_draws(EXAMPLE_SEED));
    }

    #[test]
    fn another_seed_gives_another_sequence() {
        assert_ne!(first_draws(EXAMPLE_SEED), first_draws(OTHER_SEED));
    }

    #[test]
    fn a_number_below_a_limit_never_reaches_it() {
        let mut random: Random = Random::new(EXAMPLE_SEED);
        let limit: usize = 3;
        assert!((0..DRAW_COUNT).all(|_: usize| random.below(limit) < limit));
    }

    #[test]
    fn every_whole_number_of_a_range_is_drawn_both_ends_included() {
        let mut random: Random = Random::new(EXAMPLE_SEED);
        let mut drawn_numbers: Vec<i64> = (0..DRAW_COUNT)
            .map(|_: usize| random.whole_number_in(-2..=2))
            .collect();
        drawn_numbers.sort();
        drawn_numbers.dedup();
        assert_eq!(drawn_numbers, [-2, -1, 0, 1, 2]);
    }

    #[test]
    fn a_fraction_is_from_0_to_below_1() {
        let mut random: Random = Random::new(EXAMPLE_SEED);
        assert!((0..DRAW_COUNT).all(|_: usize| (0.0..1.0).contains(&random.fraction())));
    }

    #[test]
    fn a_chance_of_0_percent_never_comes() {
        let mut random: Random = Random::new(EXAMPLE_SEED);
        assert!((0..DRAW_COUNT).all(|_: usize| !random.chance(0)));
    }

    #[test]
    fn a_chance_of_100_percent_always_comes() {
        let mut random: Random = Random::new(EXAMPLE_SEED);
        assert!((0..DRAW_COUNT).all(|_: usize| random.chance(100)));
    }
}
