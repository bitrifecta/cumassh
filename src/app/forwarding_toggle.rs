use uuid::Uuid;

use crate::{
    app::{App, FocusArea, sessions::Session},
    ssh::ConnectRequest,
};

impl App {
    pub(super) fn toggle_selected_forward_session(&mut self) {
        let Some(profile) = self.selected_profile().cloned() else {
            self.status_message = "no profile selected".to_string();
            return;
        };

        if profile.forwards.is_empty() {
            self.status_message = format!("{} has no forwarding rules", profile.name);
            return;
        }

        if let Some(index) = self.running_forwarding_session_index_for_profile(profile.id) {
            self.close_forwarding_session(index);
            return;
        }

        if self.has_running_profile_session(profile.id) {
            self.focus = FocusArea::Forwarding;
            self.status_message = format!(
                "{} forwards already active through a terminal session",
                profile.name
            );
            self.record_diagnostic("forwarding", self.status_message.clone());
            return;
        }

        let terminal_size = self.session_viewport();
        let request = ConnectRequest::forwarding(profile.clone(), terminal_size);
        let session_id = request.session_id;
        let session = Session::forwarding(session_id, profile.clone(), terminal_size);

        self.sessions.push(session);
        let index = self.sessions.len() - 1;
        self.focus = FocusArea::Forwarding;
        self.connect_session(index, request, "forwarding");
    }

    pub(super) fn has_running_profile_session(&self, profile_id: Uuid) -> bool {
        self.running_session_index_for_profile(profile_id).is_some()
    }

    fn close_forwarding_session(&mut self, index: usize) {
        let Some(session) = self.sessions.get_mut(index) else {
            self.status_message = "forwarding session no longer exists".to_string();
            return;
        };

        let name = session.profile().name.clone();
        let result = session.close();

        if self.active_session == Some(index) {
            self.active_session = self.first_interactive_session_index();
        }

        self.focus = FocusArea::Forwarding;
        match result {
            Ok(()) => self.status_message = format!("stopping forwarding for {name}"),
            Err(message) => {
                self.status_message = format!("forwarding stop failed for {name}: {message}");
            }
        }
        self.record_diagnostic("forwarding", self.status_message.clone());
    }

    fn running_forwarding_session_index_for_profile(&self, profile_id: Uuid) -> Option<usize> {
        self.sessions.iter().position(|session| {
            session.is_forwarding()
                && session.profile().id == profile_id
                && session.state().is_active_or_pending()
        })
    }

    fn running_session_index_for_profile(&self, profile_id: Uuid) -> Option<usize> {
        self.sessions.iter().position(|session| {
            session.profile().id == profile_id && session.state().is_active_or_pending()
        })
    }
}
