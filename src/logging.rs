use std::{collections::VecDeque, time::SystemTime};

use crate::security::sanitize_text;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticEvent {
    category: String,
    message: String,
    sequence: u64,
}

impl DiagnosticEvent {
    fn new(category: impl Into<String>, message: impl Into<String>, sequence: u64) -> Self {
        Self {
            category: sanitize_text(&category.into()),
            message: sanitize_text(&message.into()),
            sequence,
        }
    }

    pub fn category(&self) -> &str {
        &self.category
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn sequence(&self) -> u64 {
        self.sequence
    }
}

#[derive(Debug, Clone)]
pub struct DiagnosticsBuffer {
    capacity: usize,
    next_sequence: u64,
    started_at: SystemTime,
    events: VecDeque<DiagnosticEvent>,
}

impl DiagnosticsBuffer {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            next_sequence: 1,
            started_at: SystemTime::now(),
            events: VecDeque::new(),
        }
    }

    pub fn push(&mut self, category: impl Into<String>, message: impl Into<String>) {
        if self.events.len() == self.capacity {
            self.events.pop_front();
        }

        let sequence = self.next_sequence;
        self.next_sequence = self.next_sequence.saturating_add(1);
        self.events
            .push_back(DiagnosticEvent::new(category, message, sequence));
    }

    pub fn events(&self) -> impl DoubleEndedIterator<Item = &DiagnosticEvent> {
        self.events.iter()
    }

    pub fn started_at(&self) -> SystemTime {
        self.started_at
    }
}

impl Default for DiagnosticsBuffer {
    fn default() -> Self {
        Self::new(80)
    }
}

#[cfg(test)]
mod tests {
    use super::DiagnosticsBuffer;

    #[test]
    fn keeps_recent_events_and_sanitizes_messages() {
        let mut buffer = DiagnosticsBuffer::new(2);

        buffer.push("status", "connected");
        buffer.push("auth", "password=secret");
        buffer.push("status", "done");

        let events = buffer.events().cloned().collect::<Vec<_>>();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].message(), "password=<redacted>");
        assert_eq!(events[1].message(), "done");
    }
}
