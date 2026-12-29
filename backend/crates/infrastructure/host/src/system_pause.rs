use std::time::Duration;

use factory_application::ports::machine::pause::Pause;
use futures::future::{BoxFuture, FutureExt};

/// A pause of the task alone: the rest of the program goes on.
pub struct SystemPause;

impl Pause for SystemPause {
    fn wait(&self, duration: Duration) -> BoxFuture<'_, ()> {
        tokio::time::sleep(duration).boxed()
    }
}
