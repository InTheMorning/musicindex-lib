//! SSE lines (Rainbrook ADR 0008).

/// One server-sent event (Rainbrook ADR 0008).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ServerSentEvent {
    /// The event name (Rainbrook ADR 0008).
    pub event: String,
    /// The stored event identifier (Rainbrook ADR 0008).
    pub id: Option<String>,
    /// The joined data lines (Rainbrook ADR 0008).
    pub data: String,
}
/// A parser that keeps its last event identifier (Rainbrook ADR 0008).
#[derive(Clone, Debug)]
pub struct EventStreamParser {
    event_name: String,
    data: Vec<String>,
    last_event_id: Option<String>,
}
impl Default for EventStreamParser {
    fn default() -> Self {
        Self {
            event_name: "message".into(),
            data: Vec::new(),
            last_event_id: None,
        }
    }
}
impl EventStreamParser {
    /// Gives the stored identifier, with an empty identifier (Rainbrook ADR 0018).
    #[must_use]
    pub fn last_event_id(&self) -> Option<&str> {
        self.last_event_id.as_deref()
    }
    /// Reads one line without its terminator (Rainbrook ADR 0008).
    pub fn feed(&mut self, line: &str) -> Option<ServerSentEvent> {
        if line.starts_with(':') {
            return None;
        }
        if line.is_empty() {
            if self.data.is_empty() {
                return None;
            }
            let event = ServerSentEvent {
                event: if self.event_name.is_empty() {
                    "message".into()
                } else {
                    self.event_name.clone()
                },
                id: self.last_event_id.clone(),
                data: self.data.join("\n"),
            };
            self.event_name = "message".into();
            self.data.clear();
            return Some(event);
        }
        if let Some((field, raw)) = line.split_once(':') {
            let value = raw.strip_prefix(' ').unwrap_or(raw);
            match field {
                "event" => self.event_name = value.into(),
                "data" => self.data.push(value.into()),
                "id" if !value.contains('\0') => self.last_event_id = Some(value.into()),
                _ => {}
            }
        } else {
            match line {
                "event" => self.event_name.clear(),
                "data" => self.data.push(String::new()),
                _ => {}
            }
        }
        None
    }
}
