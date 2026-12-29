//! The lock that lets only one copy of the program run on a database: what the model takes for granted, made a fact.

pub mod program_lock_error;

use futures::future::BoxFuture;

use crate::ports::program_lock::program_lock_error::ProgramLockError;

/// The lock of one database. It is asked for before anything else is read or changed there.
pub trait ProgramLock: Send + Sync {
    /// Takes the lock for as long as the program runs; refused while another copy holds it.
    fn take(&self) -> BoxFuture<'_, Result<Box<dyn HeldProgramLock>, ProgramLockError>>;
}

/// The lock while this program holds it. It is let go when this is dropped, and when the program ends or dies.
pub trait HeldProgramLock: Send {
    /// Ends only when the lock is lost while the program runs, with the reason. Another copy can take it from then on,
    /// so the program must stop.
    fn lost(self: Box<Self>) -> BoxFuture<'static, ProgramLockError>;
}
