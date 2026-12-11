//! Time comes from a port. The example uses one fixed instant so replay is exact.

use crate::billing::api::Clock;

pub(crate) struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> &'static str {
        "2026-01-02T03:04:05Z"
    }
}
