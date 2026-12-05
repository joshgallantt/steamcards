use std::sync::Arc;

use jiff::{SignedDuration, Timestamp};

use crate::Clock;

/// A clock that reads `start` now, and moves with tokio's time from here:
/// on paused time, hours pass in moments.
pub fn clock_from(start: Timestamp) -> Clock {
    let started = tokio::time::Instant::now();
    Arc::new(move || start + SignedDuration::try_from(started.elapsed()).unwrap_or_default())
}
