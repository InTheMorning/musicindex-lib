//! The seek window of an HLS stream (Rainbrook ADR 0035 §The HLS window).
//!
//! Each value is in seconds on the time line of the player item.

/// The distance of the back control (Rainbrook ADR 0035 §The HLS window item 5).
pub const BACK_SECONDS: f64 = 15.0;

// Swift `min` and `max` give these results, also with NaN.
fn swift_min(x: f64, y: f64) -> f64 {
    if y < x { y } else { x }
}
fn swift_max(x: f64, y: f64) -> f64 {
    if y >= x { y } else { x }
}

/// The seek window of an HLS stream
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HlsWindow {
    /// The start of the range
    pub start: f64,
    /// The live edge
    pub live_edge: f64,
    /// The target duration of the media playlist
    pub target_duration: f64,
    /// The buffer setting of the app
    pub buffer_setting: f64,
}

impl HlsWindow {
    /// Makes a window, and gives `None` when the range is empty or an input is not valid
    #[must_use]
    pub fn new(
        start: f64,
        live_edge: f64,
        target_duration: f64,
        buffer_setting: f64,
    ) -> Option<Self> {
        let finite = [start, live_edge, target_duration, buffer_setting]
            .iter()
            .all(|v| v.is_finite());
        (finite && live_edge > start && target_duration > 0.0).then_some(Self {
            start,
            live_edge,
            target_duration,
            buffer_setting,
        })
    }

    /// The length of the range
    #[must_use]
    pub fn length(&self) -> f64 {
        self.live_edge - self.start
    }

    /// Item 2: the larger of the buffer setting and three target durations, limited to the range
    #[must_use]
    pub fn effective_offset(&self) -> f64 {
        swift_min(
            swift_max(self.buffer_setting, 3.0 * self.target_duration),
            self.length(),
        )
    }

    /// Item 3: the latest position, three target durations before the live edge
    #[must_use]
    pub fn latest_position(&self) -> f64 {
        swift_max(self.start, self.live_edge - 3.0 * self.target_duration)
    }

    /// Items 3 and 6: limits a position to the allowed part of the window
    #[must_use]
    pub fn clamp(&self, position: f64) -> f64 {
        if !position.is_finite() {
            return self.start;
        }
        swift_min(swift_max(position, self.start), self.latest_position())
    }

    /// Item 5: moves back 15 seconds and stops at the start of the window
    #[must_use]
    pub fn back_position(&self, position: f64) -> f64 {
        self.clamp(position - BACK_SECONDS)
    }

    /// Item 7: keeps the buffer setting before the live edge
    #[must_use]
    pub fn go_live_position(&self) -> f64 {
        self.clamp(self.live_edge - self.effective_offset())
    }

    /// The distance behind the live edge, or zero at or beyond it
    #[must_use]
    pub fn distance_behind(&self, position: f64) -> f64 {
        swift_max(0.0, self.live_edge - position)
    }

    /// Item 8: shows Go live when the distance exceeds the threshold
    #[must_use]
    pub fn shows_go_live(&self, position: f64) -> bool {
        self.distance_behind(position) > self.effective_offset() + 2.0 * self.target_duration
    }

    /// Item 10: a position before the range needs a new player item
    #[must_use]
    pub fn contains(&self, position: f64) -> bool {
        position.is_finite() && self.start <= position
    }
}
