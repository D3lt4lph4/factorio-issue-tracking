//! What a test writes to the server log, kept as text. Also used by the tests of `back_end`.

use std::cell::RefCell;
use std::io::Write;
use std::sync::Once;

thread_local! {
    static BYTES_WRITTEN_BY_THREAD: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

static ONE_LOG_FOR_THE_PROCESS: Once = Once::new();

/// The log lines written by the thread of the test since `start`: each test runs on a thread of its own.
/// The subscriber itself is global, because one set per thread misses events when tests run side by side.
pub struct CapturedLog;

struct ThreadLogWriter;

impl Write for ThreadLogWriter {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        BYTES_WRITTEN_BY_THREAD
            .with_borrow_mut(|written_bytes: &mut Vec<u8>| written_bytes.extend_from_slice(bytes));
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl CapturedLog {
    pub fn start() -> Self {
        ONE_LOG_FOR_THE_PROCESS.call_once(|| {
            tracing_subscriber::fmt()
                .with_ansi(false)
                .with_writer(|| ThreadLogWriter)
                .init();
        });
        BYTES_WRITTEN_BY_THREAD.with_borrow_mut(Vec::clear);
        Self
    }

    pub fn text(&self) -> String {
        BYTES_WRITTEN_BY_THREAD
            .with_borrow(|written_bytes: &Vec<u8>| String::from_utf8(written_bytes.clone()))
            .unwrap()
    }
}
