//! Where the core reads the time: the system's clocks, and in debug builds ones that read what
//! they're set to, so that tests control the time completely.

#[cfg(any(test, debug_assertions))]
use std::sync::Mutex;
use std::time::Instant;

use jiff::{SignedDuration, Timestamp};

#[cfg(any(test, debug_assertions))]
use crate::lock::lock;

/// One moment, by both of the system's clocks.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Moment {
    /// The time the user sees, which can be set.
    pub(crate) at: Timestamp,
    /// The time the Mac has been awake, which stops while it sleeps, as `Instant` does.
    awake: Instant,
}

impl Moment {
    /// How long the Mac has been awake since `earlier`.
    pub(crate) fn awake_since(self, earlier: Self) -> SignedDuration {
        #[expect(
            clippy::expect_used,
            reason = "no Mac stays awake for the 292 billion years it holds"
        )]
        SignedDuration::try_from(self.awake.saturating_duration_since(earlier.awake))
            .expect("a time awake fits")
    }
}

/// Where the core reads the time.
pub(crate) trait Clock: Send + Sync {
    fn now(&self) -> Moment;
}

/// The system's clocks.
pub(crate) struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Moment {
        Moment {
            at: Timestamp::now(),
            awake: Instant::now(),
        }
    }
}

/// Clocks that read what they're set to.
#[cfg(any(test, debug_assertions))]
#[derive(Debug)]
pub(crate) struct ManualClock(Mutex<Moment>);

#[cfg(any(test, debug_assertions))]
impl ManualClock {
    pub(crate) fn new(now: Timestamp) -> Self {
        Self(Mutex::new(Moment {
            at: now,
            awake: Instant::now(),
        }))
    }

    /// Moves the time to `now` with the Mac awake.
    pub(crate) fn set(&self, now: Timestamp) {
        let mut moment = lock(&self.0);
        let passed = now.duration_since(moment.at).max(SignedDuration::ZERO);
        moment.awake += passed.unsigned_abs();
        moment.at = now;
    }

    /// Moves the time to `now` with no time awake passing.
    pub(crate) fn jump(&self, now: Timestamp) {
        lock(&self.0).at = now;
    }
}

#[cfg(any(test, debug_assertions))]
impl Clock for ManualClock {
    fn now(&self) -> Moment {
        *lock(&self.0)
    }
}
