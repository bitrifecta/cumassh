use std::{io, time::Duration};

use crossterm::event::{Event as CrosstermEvent, EventStream, KeyEvent, MouseEventKind};
use futures::StreamExt;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::time::{self, Interval};

use crate::ssh::SessionEvent;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppEvent {
    Key(KeyEvent),
    MouseScroll(MouseScrollDirection),
    Resize(u16, u16),
    Session(SessionEvent),
    Tick,
    Ignored,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseScrollDirection {
    Up,
    Down,
}

pub struct EventSource {
    reader: EventStream,
    session_events: UnboundedReceiver<SessionEvent>,
    session_sender: UnboundedSender<SessionEvent>,
    tick: Interval,
}

impl EventSource {
    pub fn new(tick_rate: Duration) -> Self {
        let (session_sender, session_events) = unbounded_channel();

        Self {
            reader: EventStream::new(),
            session_events,
            session_sender,
            tick: time::interval(tick_rate),
        }
    }

    pub fn session_sender(&self) -> UnboundedSender<SessionEvent> {
        self.session_sender.clone()
    }

    pub async fn next(&mut self) -> io::Result<AppEvent> {
        tokio::select! {
            _ = self.tick.tick() => Ok(AppEvent::Tick),
            maybe_session_event = self.session_events.recv() => match maybe_session_event {
                Some(event) => Ok(AppEvent::Session(event)),
                None => Ok(AppEvent::Ignored),
            },
            maybe_event = self.reader.next() => match maybe_event {
                Some(Ok(event)) => Ok(map_crossterm_event(event)),
                Some(Err(error)) => Err(error),
                None => Ok(AppEvent::Ignored),
            },
        }
    }
}

fn map_crossterm_event(event: CrosstermEvent) -> AppEvent {
    match event {
        CrosstermEvent::Key(key) => AppEvent::Key(key),
        CrosstermEvent::Mouse(mouse) => match mouse.kind {
            MouseEventKind::ScrollUp => AppEvent::MouseScroll(MouseScrollDirection::Up),
            MouseEventKind::ScrollDown => AppEvent::MouseScroll(MouseScrollDirection::Down),
            _ => AppEvent::Ignored,
        },
        CrosstermEvent::Resize(columns, rows) => AppEvent::Resize(columns, rows),
        CrosstermEvent::FocusGained | CrosstermEvent::FocusLost | CrosstermEvent::Paste(_) => {
            AppEvent::Ignored
        }
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::{
        Event as CrosstermEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
    };

    use super::{AppEvent, MouseScrollDirection, map_crossterm_event};

    #[test]
    fn maps_mouse_wheel_scroll_events() {
        let scroll_up = MouseEvent {
            kind: MouseEventKind::ScrollUp,
            column: 20,
            row: 10,
            modifiers: KeyModifiers::NONE,
        };
        let scroll_down = MouseEvent {
            kind: MouseEventKind::ScrollDown,
            column: 20,
            row: 10,
            modifiers: KeyModifiers::NONE,
        };

        assert_eq!(
            map_crossterm_event(CrosstermEvent::Mouse(scroll_up)),
            AppEvent::MouseScroll(MouseScrollDirection::Up)
        );
        assert_eq!(
            map_crossterm_event(CrosstermEvent::Mouse(scroll_down)),
            AppEvent::MouseScroll(MouseScrollDirection::Down)
        );
    }

    #[test]
    fn ignores_non_scroll_mouse_events() {
        let drag = MouseEvent {
            kind: MouseEventKind::Drag(MouseButton::Left),
            column: 20,
            row: 10,
            modifiers: KeyModifiers::NONE,
        };

        assert_eq!(
            map_crossterm_event(CrosstermEvent::Mouse(drag)),
            AppEvent::Ignored
        );
    }
}
