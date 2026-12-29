use std::time::Duration;

use futures::future::BoxFuture;

/// Lets time pass before going on.
pub trait Pause: Send + Sync {
    fn wait(&self, duration: Duration) -> BoxFuture<'_, ()>;
}
