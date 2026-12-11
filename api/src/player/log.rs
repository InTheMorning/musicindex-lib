//! The playback log (Rainbrook ADR 0022).

use serde::{Deserialize, Serialize};

/// A playback event that the app records
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LogEntry {
    /// The app gives seconds from 2001-01-01T00:00:00Z, as the Swift encoder does.
    /// Android gives `System.currentTimeMillis() / 1000.0 - 978307200.0`.
    pub date: f64,
    /// The app supplies the playback event text.
    pub text: String,
}

/// An operation that the app sends to the log
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum LogEvent {
    /// The app records a playback event.
    Add {
        /// The app supplies the event time and text.
        entry: LogEntry,
    },
    /// The app removes all log entries.
    Clear,
}

/// The last 500 playback events that the app keeps, oldest first
///
/// # Examples
/// ```
/// use musicindex_api::player::PlaybackLog;
/// assert!(PlaybackLog::new().view().is_empty());
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlaybackLog {
    entries: Vec<LogEntry>,
}
impl PlaybackLog {
    /// Makes an empty log for the app
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Applies an app event and keeps the last 500 entries
    pub fn update(&mut self, event: LogEvent) {
        match event {
            LogEvent::Add { entry } => {
                self.entries.push(entry);
                self.trim();
            }
            LogEvent::Clear => self.entries.clear(),
        }
    }
    /// Gives the complete log view for the app
    #[must_use]
    pub fn view(&self) -> Vec<LogEntry> {
        self.entries.clone()
    }
    /// Reads the log bytes that the app loaded
    ///
    /// # Errors
    /// Gives an error for invalid JSON or incorrect entry types.
    pub fn read(bytes: &[u8]) -> Result<Self, serde_json::Error> {
        let mut log = Self {
            entries: serde_json::from_slice(bytes)?,
        };
        log.trim();
        Ok(log)
    }
    /// Gives the JSON bytes that the app writes to its log file
    #[must_use]
    pub fn to_json(&self) -> Vec<u8> {
        serde_json::to_vec(&self.entries).unwrap_or_default()
    }
    /// Gives one line per entry with UTC time and milliseconds
    #[must_use]
    pub fn text(&self) -> String {
        self.entries
            .iter()
            .map(|v| format!("{} {}", timestamp(v.date), v.text))
            .collect::<Vec<_>>()
            .join("\n")
    }
    fn trim(&mut self) {
        if self.entries.len() > 500 {
            self.entries.drain(..self.entries.len() - 500);
        }
    }
}

// Convert civil days with the Gregorian 400-year cycle, using the Unix epoch.
#[expect(
    clippy::cast_possible_truncation,
    reason = "Calendar arithmetic needs whole milliseconds from Double seconds"
)]
fn timestamp(date: f64) -> String {
    let millis = ((date + 978_307_200.0) * 1000.0).round() as i64;
    let seconds = millis.div_euclid(1000);
    let day = seconds.div_euclid(86_400);
    let time = seconds.rem_euclid(86_400);
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let y = year + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z",
        time / 3600,
        time / 60 % 60,
        time % 60,
        millis.rem_euclid(1000)
    )
}
