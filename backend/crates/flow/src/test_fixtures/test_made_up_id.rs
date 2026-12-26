use std::sync::atomic::{AtomicI64, Ordering};

/// Far above every id a test writes itself, so that the two never meet.
const FIRST_MADE_UP_ID: i64 = 1_000;

static NEXT_MADE_UP_ID: AtomicI64 = AtomicI64::new(FIRST_MADE_UP_ID);

/// An id for a thing whose id no test reads, different from every other and higher than those made up before it.
pub fn made_up_id() -> i64 {
    NEXT_MADE_UP_ID.fetch_add(1, Ordering::Relaxed)
}
