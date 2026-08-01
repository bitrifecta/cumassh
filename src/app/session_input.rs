use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::{
    app::{App, FocusArea, sessions::Session},
    terminal::input::encode_key_event,
};

const SESSION_PREFIX_HELP: &str = "Ctrl-T command: o switch, Tab focus, Left/Right tabs, PgUp/PgDn scroll, h/p profiles, f forwards";
const MOUSE_SCROLL_ROWS: i16 = 3;

impl App {
    pub(super) fn should_route_key_to_active_session(&self, key: KeyEvent) -> bool {
        self.modal.is_none()
            && self.focus == FocusArea::Sessions
            && self
                .active_session()
                .is_some_and(|session| session.state().accepts_input())
            && matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat)
    }

    pub(super) fn handle_session_key(&mut self, key: KeyEvent) {
        if self.session_key_prefix {
            self.session_key_prefix = false;
            self.handle_session_prefix_key(key);
            return;
        }

        if is_session_prefix_key(key) {
            self.session_key_prefix = true;
            self.status_message = SESSION_PREFIX_HELP.to_string();
            return;
        }

        if self.handle_direct_session_shortcut(key) {
            return;
        }

        if key.modifiers.contains(KeyModifiers::CONTROL) {
            match key.code {
                KeyCode::Char('g') | KeyCode::Char('G') => {
                    self.focus_profile_sidebar();
                    return;
                }
                KeyCode::Char('b') | KeyCode::Char('B') => {
                    self.toggle_profile_sidebar();
                    return;
                }
                KeyCode::Char('w') | KeyCode::Char('W') => {
                    self.close_active_session();
                    return;
                }
                _ => {}
            }
        }

        self.write_key_to_active_session(key);
    }

    fn handle_direct_session_shortcut(&mut self, key: KeyEvent) -> bool {
        if !key.modifiers.contains(KeyModifiers::ALT) {
            return false;
        }

        match key.code {
            KeyCode::Char('h') | KeyCode::Char('H') | KeyCode::Char('p') | KeyCode::Char('P') => {
                self.focus_profile_sidebar();
            }
            KeyCode::Char('f') | KeyCode::Char('F') => self.open_forwarding_panel(),
            KeyCode::Char('s') | KeyCode::Char('S') => {
                self.focus = FocusArea::Sessions;
                self.status_message = "focus moved to sessions".to_string();
            }
            KeyCode::Char('e') | KeyCode::Char('E') => self.open_edit_profile_form(),
            KeyCode::Char('d') | KeyCode::Char('D') => self.ask_delete_selected_profile(),
            KeyCode::Char('o') | KeyCode::Char('O') => self.open_session_switcher(),
            KeyCode::Char(':') => self.open_command_palette(),
            KeyCode::Char('?') | KeyCode::F(1) => {
                self.modal = Some(crate::app::Modal::Help);
                self.status_message = "help open".to_string();
            }
            KeyCode::Left | KeyCode::Char('[') => self.previous_session(),
            KeyCode::Right | KeyCode::Char(']') => self.next_session(),
            KeyCode::PageUp => self.scroll_active_terminal(self.page_scroll_rows()),
            KeyCode::PageDown => self.scroll_active_terminal(-self.page_scroll_rows()),
            KeyCode::Up | KeyCode::Char('k') | KeyCode::Char('K') => {
                self.scroll_active_terminal(1);
            }
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Char('J') => {
                self.scroll_active_terminal(-1);
            }
            KeyCode::Home | KeyCode::Char('g') => self.scroll_active_terminal_to_top(),
            KeyCode::End | KeyCode::Char('G') => self.scroll_active_terminal_to_bottom(),
            _ => return false,
        }

        true
    }

    fn handle_session_prefix_key(&mut self, key: KeyEvent) {
        if is_session_prefix_key(key) {
            self.write_key_to_active_session(key);
            return;
        }

        if is_profile_sidebar_key(key) {
            self.write_key_to_active_session(key);
            return;
        }

        match key.code {
            KeyCode::Esc => {
                self.status_message = "session command canceled".to_string();
            }
            KeyCode::Tab => self.move_focus_from_session(1),
            KeyCode::BackTab => self.move_focus_from_session(-1),
            KeyCode::Char('h') | KeyCode::Char('H') | KeyCode::Char('p') | KeyCode::Char('P') => {
                self.focus_profile_sidebar();
            }
            KeyCode::Char('f') | KeyCode::Char('F') => self.open_forwarding_panel(),
            KeyCode::Char('o') | KeyCode::Char('O') => self.open_session_switcher(),
            KeyCode::Char('s') | KeyCode::Char('S') => {
                self.focus = FocusArea::Sessions;
                self.status_message = "focus moved to sessions".to_string();
            }
            KeyCode::Char(':') => self.open_command_palette(),
            KeyCode::Char('?') | KeyCode::F(1) => {
                self.modal = Some(crate::app::Modal::Help);
                self.status_message = "help open".to_string();
            }
            KeyCode::Left | KeyCode::Char('[') => self.previous_session(),
            KeyCode::Right | KeyCode::Char(']') => self.next_session(),
            KeyCode::PageUp => self.scroll_active_terminal(self.page_scroll_rows()),
            KeyCode::PageDown => self.scroll_active_terminal(-self.page_scroll_rows()),
            KeyCode::Up | KeyCode::Char('k') | KeyCode::Char('K') => self.scroll_active_terminal(1),
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Char('J') => {
                self.scroll_active_terminal(-1);
            }
            KeyCode::Home | KeyCode::Char('g') => self.scroll_active_terminal_to_top(),
            KeyCode::End | KeyCode::Char('G') => self.scroll_active_terminal_to_bottom(),
            _ => {
                self.status_message = format!("unknown session command; {SESSION_PREFIX_HELP}");
            }
        }
    }

    fn write_key_to_active_session(&mut self, key: KeyEvent) {
        let application_cursor = self
            .active_session()
            .is_some_and(|session| session.screen().application_cursor());

        let Some(bytes) = encode_key_event(key, application_cursor) else {
            return;
        };

        let Some(session) = self.active_session_mut() else {
            return;
        };

        if let Err(message) = session.write_input(&bytes) {
            self.status_message = format!("input failed: {message}");
        }
    }

    fn move_focus_from_session(&mut self, direction: isize) {
        if direction.is_negative() {
            self.move_focus_previous();
        } else {
            self.move_focus_next();
        }
    }

    pub(super) fn scroll_active_terminal(&mut self, rows: i16) {
        let Some(session) = self.active_session_mut() else {
            self.status_message = "no active session".to_string();
            return;
        };

        let offset = if rows.is_negative() {
            session.scroll_screen_down(rows.unsigned_abs().into())
        } else {
            session.scroll_screen_up(rows.unsigned_abs().into())
        };

        self.status_message = scroll_status(offset);
    }

    fn scroll_active_terminal_to_top(&mut self) {
        let Some(session) = self.active_session_mut() else {
            self.status_message = "no active session".to_string();
            return;
        };

        self.status_message = scroll_status(session.scroll_screen_top());
    }

    fn scroll_active_terminal_to_bottom(&mut self) {
        let Some(session) = self.active_session_mut() else {
            self.status_message = "no active session".to_string();
            return;
        };

        self.status_message = scroll_status(session.scroll_screen_bottom());
    }

    fn page_scroll_rows(&self) -> i16 {
        self.session_viewport()
            .rows()
            .saturating_sub(1)
            .max(1)
            .min(i16::MAX as u16) as i16
    }

    pub(super) fn mouse_scroll_rows(&self) -> i16 {
        MOUSE_SCROLL_ROWS
    }

    fn previous_session(&mut self) {
        let indices = self.interactive_session_indices();

        if indices.is_empty() {
            self.active_session = None;
            self.status_message = "no sessions open".to_string();
            return;
        }

        let current = self
            .active_session
            .and_then(|index| indices.iter().position(|candidate| *candidate == index))
            .unwrap_or_default();
        let next = current.saturating_sub(1);
        self.set_active_session(indices[next]);
    }

    fn next_session(&mut self) {
        let indices = self.interactive_session_indices();

        if indices.is_empty() {
            self.active_session = None;
            self.status_message = "no sessions open".to_string();
            return;
        }

        let current = self
            .active_session
            .and_then(|index| indices.iter().position(|candidate| *candidate == index))
            .unwrap_or_default();
        let next = current.saturating_add(1).min(indices.len() - 1);
        self.set_active_session(indices[next]);
    }

    pub(super) fn set_active_session(&mut self, index: usize) {
        if let Some(session) = self.sessions.get_mut(index) {
            if !session.is_interactive() {
                self.status_message = "forwarding sessions do not have terminal tabs".to_string();
                return;
            }

            session.clear_dirty();
            self.active_session = Some(index);
            self.status_message = format!("active session {}", session.profile().name);
        }
    }

    pub(super) fn active_session_mut(&mut self) -> Option<&mut Session> {
        let active_session = self.active_session?;
        let session = self.sessions.get_mut(active_session)?;

        session.is_interactive().then_some(session)
    }
}

fn is_session_prefix_key(key: KeyEvent) -> bool {
    key.modifiers.contains(KeyModifiers::CONTROL)
        && matches!(key.code, KeyCode::Char('t') | KeyCode::Char('T'))
}

fn is_profile_sidebar_key(key: KeyEvent) -> bool {
    key.modifiers.contains(KeyModifiers::CONTROL)
        && matches!(key.code, KeyCode::Char('b') | KeyCode::Char('B'))
}

fn scroll_status(offset: usize) -> String {
    if offset == 0 {
        "terminal scrollback at live output".to_string()
    } else {
        format!("terminal scrollback {offset} row(s) above live output")
    }
}
