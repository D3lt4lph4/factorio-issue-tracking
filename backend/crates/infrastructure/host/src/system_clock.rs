use chrono::{DateTime, Utc};
use factory_application::ports::machine::clock::Clock;

/// The clock of the machine.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}
