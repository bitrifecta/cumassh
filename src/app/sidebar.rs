use crate::app::{App, FocusArea};

impl App {
    pub(super) fn toggle_profile_sidebar(&mut self) {
        self.profile_sidebar_visible = !self.profile_sidebar_visible;

        if !self.profile_sidebar_visible && self.focus == FocusArea::Hosts {
            self.focus = FocusArea::Sessions;
        }

        self.resize(self.viewport);

        self.status_message = if self.profile_sidebar_visible {
            "profile sidebar shown".to_string()
        } else {
            "profile sidebar hidden".to_string()
        };
        self.record_diagnostic("ui", self.status_message.clone());
    }

    pub fn profile_sidebar_visible(&self) -> bool {
        self.profile_sidebar_visible
    }

    pub(super) fn focus_profile_sidebar(&mut self) {
        self.profile_sidebar_visible = true;
        self.focus = FocusArea::Hosts;
        self.resize(self.viewport);
        self.status_message = "focus moved to profiles".to_string();
    }

    pub(super) fn move_focus_next(&mut self) {
        self.focus = self.visible_focus_after(self.focus.next(), FocusDirection::Next);
        self.status_message = format!("focus moved to {}", self.focus.label());
    }

    pub(super) fn move_focus_previous(&mut self) {
        self.focus = self.visible_focus_after(self.focus.previous(), FocusDirection::Previous);
        self.status_message = format!("focus moved to {}", self.focus.label());
    }

    fn visible_focus_after(&self, focus: FocusArea, direction: FocusDirection) -> FocusArea {
        if self.profile_sidebar_visible || focus != FocusArea::Hosts {
            return focus;
        }

        match direction {
            FocusDirection::Next => focus.next(),
            FocusDirection::Previous => focus.previous(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FocusDirection {
    Next,
    Previous,
}
