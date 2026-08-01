use std::time::Instant;

use uuid::Uuid;

use crate::{
    app::{App, FocusArea, sessions::Session},
    ssh::{ConnectRequest, ReconnectDecision, SessionEvent, SshBackend},
    terminal::Viewport,
};

impl App {
    pub fn resize(&mut self, viewport: Viewport) {
        self.viewport = viewport;
        let session_viewport = self.session_viewport();

        for session in &mut self.sessions {
            session.resize(session_viewport);
        }
    }

    pub(super) fn open_selected_profile_session(&mut self) {
        let Some(profile) = self.selected_profile().cloned() else {
            self.status_message = "no profile selected".to_string();
            return;
        };

        if let Some(index) = self.interactive_session_index_for_profile(profile.id) {
            self.open_existing_profile_session(index);
            return;
        }

        let terminal_size = self.session_viewport();
        let request = ConnectRequest::new(profile.clone(), terminal_size);
        let session_id = request.session_id;
        let session = Session::connecting(session_id, profile.clone(), terminal_size);
        self.sessions.push(session);
        let index = self.sessions.len() - 1;
        self.active_session = Some(index);
        self.focus = FocusArea::Sessions;

        self.connect_session(index, request, "connect");
    }

    fn open_existing_profile_session(&mut self, index: usize) {
        self.set_active_session(index);
        self.focus = FocusArea::Sessions;

        let should_reconnect = self
            .sessions
            .get(index)
            .is_some_and(|session| session.state().can_manual_reconnect());

        if should_reconnect {
            self.reconnect_session(index, "manual reconnect");
        }
    }

    pub(super) fn handle_session_event(&mut self, event: SessionEvent) {
        match event {
            SessionEvent::Output { session_id, bytes } => {
                let Some(index) = self.session_index(session_id) else {
                    return;
                };

                let active = self.active_session == Some(index);
                if let Some(session) = self.sessions.get_mut(index) {
                    session.process_output(&bytes, active);
                }
            }
            SessionEvent::Exited { session_id, status } => {
                let now = Instant::now();
                if let Some(session) = self.session_mut(session_id) {
                    let name = session.profile().name.clone();
                    let _decision = session.mark_exited(status, now);
                    self.status_message = format!("{name} {}", session.last_message());
                    self.record_diagnostic("session", self.status_message.clone());
                }
            }
            SessionEvent::Error {
                session_id,
                message,
            } => {
                let now = Instant::now();
                if let Some(session) = self.session_mut(session_id) {
                    let name = session.profile().name.clone();
                    let _decision = session.mark_error(message.clone(), now);
                    self.status_message = format!("{name} {}", session.last_message());
                    self.record_diagnostic("session", self.status_message.clone());
                }
            }
        }
    }

    pub(super) fn handle_tick(&mut self) {
        self.tick_count = self.tick_count.saturating_add(1);

        let now = Instant::now();
        let ready_sessions = self
            .sessions
            .iter()
            .enumerate()
            .filter_map(|(index, session)| session.reconnect_ready(now).then_some(index))
            .collect::<Vec<_>>();

        for index in ready_sessions {
            self.start_due_reconnect(index);
        }
    }

    fn start_due_reconnect(&mut self, index: usize) {
        let Some(attempt) = self
            .sessions
            .get_mut(index)
            .and_then(Session::begin_reconnect_attempt)
        else {
            return;
        };

        let Some(session) = self.sessions.get(index) else {
            return;
        };

        let request = ConnectRequest::with_session_id_and_mode(
            session.id(),
            session.profile().clone(),
            self.session_viewport(),
            session.connect_mode(),
        );
        self.connect_session(index, request, &format!("reconnect attempt {attempt}"));
    }

    pub(super) fn connect_session(&mut self, index: usize, request: ConnectRequest, label: &str) {
        let profile_name = request.profile.name.clone();

        match self.ssh_backend.connect(request) {
            Ok(handle) => {
                let process_id = handle.process_id();
                if let Some(session) = self.sessions.get_mut(index) {
                    session.set_handle(handle);
                }

                self.status_message = match process_id {
                    Some(process_id) => {
                        format!("{label} connected {profile_name} with ssh pid {process_id}")
                    }
                    None => format!("{label} connected {profile_name}"),
                };
                self.record_diagnostic("session", self.status_message.clone());
            }
            Err(error) => {
                let now = Instant::now();
                if let Some(session) = self.sessions.get_mut(index) {
                    let decision = session.mark_error(error.to_string(), now);
                    self.status_message = match decision {
                        ReconnectDecision::Scheduled(_) => session.last_message().to_string(),
                        ReconnectDecision::Disabled | ReconnectDecision::Exhausted => {
                            session.last_message().to_string()
                        }
                    };
                    self.record_diagnostic("session", self.status_message.clone());
                }
            }
        }
    }

    pub(super) fn close_active_session(&mut self) {
        let Some(session) = self.active_session_mut() else {
            self.status_message = "no active session".to_string();
            return;
        };

        let name = session.profile().name.clone();
        match session.close() {
            Ok(()) => self.status_message = format!("closing {name}"),
            Err(message) => self.status_message = format!("close failed for {name}: {message}"),
        }
        self.record_diagnostic("session", self.status_message.clone());
    }

    pub(super) fn reconnect_active_session(&mut self) {
        let Some(index) = self.active_session else {
            self.status_message = "no active session".to_string();
            return;
        };

        self.reconnect_session(index, "manual reconnect");
    }

    fn reconnect_session(&mut self, index: usize, label: &str) {
        let (session_id, profile, mode) = {
            let Some(session) = self.sessions.get_mut(index) else {
                self.status_message = "no active session".to_string();
                return;
            };

            if !session.begin_manual_reconnect() {
                self.status_message = format!(
                    "{} is {} and cannot reconnect yet",
                    session.profile().name,
                    session.state().label()
                );
                return;
            }

            (
                session.id(),
                session.profile().clone(),
                session.connect_mode(),
            )
        };

        let request = ConnectRequest::with_session_id_and_mode(
            session_id,
            profile,
            self.session_viewport(),
            mode,
        );
        self.connect_session(index, request, label);
    }

    pub(super) fn cancel_active_reconnect(&mut self) {
        let Some(session) = self.active_session_mut() else {
            self.status_message = "no active session".to_string();
            return;
        };

        let name = session.profile().name.clone();

        if session.cancel_reconnect() {
            self.status_message = format!("reconnect canceled for {name}");
        } else {
            self.status_message = "no pending reconnect".to_string();
        }
    }

    fn session_mut(&mut self, session_id: Uuid) -> Option<&mut Session> {
        self.sessions
            .iter_mut()
            .find(|session| session.id() == session_id)
    }

    fn session_index(&self, session_id: Uuid) -> Option<usize> {
        self.sessions
            .iter()
            .position(|session| session.id() == session_id)
    }

    fn interactive_session_index_for_profile(&self, profile_id: Uuid) -> Option<usize> {
        self.sessions
            .iter()
            .rposition(|session| session.is_interactive() && session.profile().id == profile_id)
    }

    pub(super) fn session_viewport(&self) -> Viewport {
        let side_columns = if self.profile_sidebar_visible { 42 } else { 4 };
        let columns = self.viewport.columns().saturating_sub(side_columns).max(20);
        let rows = self.viewport.rows().saturating_sub(6).max(5);

        Viewport::new(columns, rows)
    }
}
