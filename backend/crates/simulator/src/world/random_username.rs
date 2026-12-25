use crate::world::random::Random;

/// The made-up people who are assigned issues and review merge requests.
const SIMULATED_USERNAMES: [&str; 5] = ["user-a", "user-b", "user-c", "user-d", "user-e"];

pub fn random_username(random: &mut Random) -> String {
    random.pick(&SIMULATED_USERNAMES).to_string()
}
