//! Receiving event counters and wrapping totals.
//!
//! Spec rule: a 4-bit event counter wraps 15 → 0, and the sender adds 1 per
//! event. The receiver acts once per step of difference from the last value
//! it saw. After boot, or after the message went stale, the first value
//! received is only recorded, never acted on, so a reconnect never replays
//! an old press.

/// Tracks one 4-bit event counter on the receiving side.
#[derive(Clone, Copy, Debug, Default)]
pub struct EventCounter {
    last: Option<u8>,
}

impl EventCounter {
    pub const fn new() -> Self {
        Self { last: None }
    }

    /// Call when the carrying message goes stale: the next value received
    /// is recorded but not acted on.
    pub fn reset(&mut self) {
        self.last = None;
    }

    /// Feed the counter from a received frame. Returns how many new events
    /// to act on (0-15).
    pub fn update(&mut self, value: u8) -> u8 {
        let value = value & 0x0F;
        let new = match self.last {
            None => 0,
            Some(last) => value.wrapping_sub(last) & 0x0F,
        };
        self.last = Some(value);
        new
    }
}

/// Tracks a wrapping u8 running total, such as CNSL_INPUTS' SPEED
/// adjustment total.
#[derive(Clone, Copy, Debug, Default)]
pub struct WrappingTotal {
    last: Option<u8>,
}

impl WrappingTotal {
    pub const fn new() -> Self {
        Self { last: None }
    }

    /// Call when the carrying message goes stale.
    pub fn reset(&mut self) {
        self.last = None;
    }

    /// Feed the total from a received frame. Returns the signed change since
    /// the last frame (the signed 8-bit wrapping difference); 0 for the first
    /// frame after boot or stale.
    pub fn update(&mut self, value: u8) -> i8 {
        let change = match self.last {
            None => 0,
            Some(last) => value.wrapping_sub(last) as i8,
        };
        self.last = Some(value);
        change
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_value_is_only_recorded() {
        let mut c = EventCounter::new();
        assert_eq!(c.update(9), 0);
        assert_eq!(c.update(9), 0, "repeat of the same frame");
        assert_eq!(c.update(10), 1);
    }

    #[test]
    fn counts_steps_and_wraps() {
        let mut c = EventCounter::new();
        c.update(14);
        assert_eq!(c.update(1), 3, "14 -> 15 -> 0 -> 1");
    }

    #[test]
    fn reset_after_stale_never_replays() {
        let mut c = EventCounter::new();
        c.update(2);
        c.reset();
        assert_eq!(c.update(7), 0);
        assert_eq!(c.update(8), 1);
    }

    #[test]
    fn wrapping_total_signed_difference() {
        let mut t = WrappingTotal::new();
        assert_eq!(t.update(250), 0, "first frame only recorded");
        assert_eq!(t.update(255), 5);
        assert_eq!(t.update(4), 5, "255 -> 4 wraps forward");
        assert_eq!(t.update(3), -1);
        assert_eq!(t.update(254), -5, "3 -> 254 wraps backward");
        t.reset();
        assert_eq!(t.update(100), 0);
    }
}
