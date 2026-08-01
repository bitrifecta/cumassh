use std::time::Instant;

use crate::app::{App, FocusArea, Modal};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionSwitcherState {
    selected: usize,
}

impl SessionSwitcherState {
    fn new(selected: usize) -> Self {
        Self { selected }
    }

    pub fn selected_index(&self) -> usize {
        self.selected
    }

    fn next(&mut self, count: usize) {
        if count == 0 {
            self.selected = 0;
            return;
        }

        self.selected = self.selected.saturating_add(1).min(count - 1);
    }

    fn previous(&mut self) {
        self.selected = self.selected.saturating_sub(1);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionSwitchItem {
    name: String,
    target: String,
    state: String,
    active: bool,
}

impl SessionSwitchItem {
    fn new(name: String, target: String, state: String, active: bool) -> Self {
        Self {
            name,
            target,
            state,
            active,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn target(&self) -> &str {
        &self.target
    }

    pub fn state(&self) -> &str {
        &self.state
    }

    pub fn active(&self) -> bool {
        self.active
    }
}

impl App {
    pub(super) fn open_session_switcher(&mut self) {
        let indices = self.interactive_session_indices();

        if indices.is_empty() {
            self.session_switcher = None;
            self.status_message = "no terminal sessions open".to_string();
            return;
        }

        let selected = self
            .active_session
            .and_then(|active| indices.iter().position(|index| *index == active))
            .unwrap_or_default();

        self.session_switcher = Some(SessionSwitcherState::new(selected));
        self.modal = Some(Modal::SessionSwitcher);
        self.status_message = format!("switch session ({} terminal session(s))", indices.len());
    }

    pub fn session_switcher(&self) -> Option<&SessionSwitcherState> {
        self.session_switcher.as_ref()
    }

    pub fn session_switch_items(&self) -> Vec<SessionSwitchItem> {
        let now = Instant::now();

        self.sessions
            .iter()
            .enumerate()
            .filter(|(_, session)| session.is_interactive())
            .map(|(index, session)| {
                SessionSwitchItem::new(
                    session.profile().name.clone(),
                    session.profile().target_label(),
                    session.state_label(now),
                    self.active_session == Some(index),
                )
            })
            .collect()
    }

    pub(super) fn next_session_switcher(&mut self) {
        let count = self.interactive_session_count();

        if let Some(switcher) = self.session_switcher.as_mut() {
            switcher.next(count);
        }
    }

    pub(super) fn previous_session_switcher(&mut self) {
        if let Some(switcher) = self.session_switcher.as_mut() {
            switcher.previous();
        }
    }

    pub(super) fn activate_selected_session(&mut self) {
        let Some(selected) = self
            .session_switcher
            .as_ref()
            .map(SessionSwitcherState::selected_index)
        else {
            self.status_message = "no session switcher is open".to_string();
            self.modal = None;
            return;
        };

        let Some(index) = self.interactive_session_indices().get(selected).copied() else {
            self.session_switcher = None;
            self.modal = None;
            self.status_message = "selected session no longer exists".to_string();
            return;
        };

        self.set_active_session(index);
        self.focus = FocusArea::Sessions;
        self.session_switcher = None;
        self.modal = None;
    }

    pub(super) fn first_interactive_session_index(&self) -> Option<usize> {
        self.sessions
            .iter()
            .position(|session| session.is_interactive())
    }

    pub(super) fn interactive_session_indices(&self) -> Vec<usize> {
        self.sessions
            .iter()
            .enumerate()
            .filter_map(|(index, session)| session.is_interactive().then_some(index))
            .collect()
    }

    pub(super) fn interactive_session_count(&self) -> usize {
        self.sessions
            .iter()
            .filter(|session| session.is_interactive())
            .count()
    }
}
