use std::time::Instant;

use crate::{
    config::model::{Profile, ReconnectConfig},
    ssh::{
        ConnectMode, ExitReport, ForwardRuntimeState, ForwardRuntimeStatus, ReconnectAttempt,
        ReconnectDecision, ReconnectScheduler, SessionHandle, SessionId, forwarding_failure_hint,
    },
    terminal::{Viewport, screen::TerminalScreen},
};

pub use super::session_state::{SessionConnectionState, SessionRole, SessionSummary};

#[derive(Debug)]
pub struct Session {
    id: SessionId,
    profile: Profile,
    role: SessionRole,
    state: SessionConnectionState,
    screen: TerminalScreen,
    handle: Option<SessionHandle>,
    reconnect_scheduler: ReconnectScheduler,
    pending_reconnect: Option<ReconnectAttempt>,
    forward_statuses: Vec<ForwardRuntimeStatus>,
    forward_output_buffer: String,
    intentional_close: bool,
    dirty: bool,
    last_message: String,
}

impl Session {
    pub fn connecting(id: SessionId, profile: Profile, viewport: Viewport) -> Self {
        Self::connecting_with_role(id, profile, viewport, SessionRole::Interactive)
    }

    pub fn forwarding(id: SessionId, profile: Profile, viewport: Viewport) -> Self {
        Self::connecting_with_role(id, profile, viewport, SessionRole::Forwarding)
    }

    fn connecting_with_role(
        id: SessionId,
        profile: Profile,
        viewport: Viewport,
        role: SessionRole,
    ) -> Self {
        let forward_statuses = profile
            .forwards
            .iter()
            .map(|_| ForwardRuntimeStatus::new(ForwardRuntimeState::Starting, None))
            .collect();

        let reconnect = reconnect_config_for_role(&profile, role);

        Self {
            id,
            reconnect_scheduler: ReconnectScheduler::new(&reconnect),
            profile,
            role,
            state: SessionConnectionState::Connecting,
            screen: TerminalScreen::new(viewport),
            handle: None,
            pending_reconnect: None,
            forward_statuses,
            forward_output_buffer: String::new(),
            intentional_close: false,
            dirty: false,
            last_message: "connecting".to_string(),
        }
    }

    pub fn id(&self) -> SessionId {
        self.id
    }

    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    pub fn connect_mode(&self) -> ConnectMode {
        match self.role {
            SessionRole::Interactive => ConnectMode::Interactive,
            SessionRole::Forwarding => ConnectMode::ForwardOnly,
        }
    }

    pub fn is_interactive(&self) -> bool {
        self.role.is_interactive()
    }

    pub fn is_forwarding(&self) -> bool {
        self.role.is_forwarding()
    }

    pub fn state(&self) -> SessionConnectionState {
        self.state
    }

    pub fn screen(&self) -> &TerminalScreen {
        &self.screen
    }

    pub fn scroll_screen_up(&mut self, rows: usize) -> usize {
        self.screen.scroll_up(rows)
    }

    pub fn scroll_screen_down(&mut self, rows: usize) -> usize {
        self.screen.scroll_down(rows)
    }

    pub fn scroll_screen_top(&mut self) -> usize {
        self.screen.scroll_top()
    }

    pub fn scroll_screen_bottom(&mut self) -> usize {
        self.screen.scroll_bottom()
    }

    pub fn last_message(&self) -> &str {
        &self.last_message
    }

    pub fn forward_status(&self, index: usize) -> Option<ForwardRuntimeStatus> {
        self.forward_statuses.get(index).cloned()
    }

    pub fn set_handle(&mut self, handle: SessionHandle) {
        self.id = handle.session_id();
        self.handle = Some(handle);
        self.state = SessionConnectionState::Connected;
        self.pending_reconnect = None;
        self.intentional_close = false;
        self.set_forward_statuses(ForwardRuntimeState::Active, None);
        self.last_message = "connected".to_string();
    }

    pub fn mark_failed(&mut self, message: String) {
        if let Some(handle) = self.handle.as_mut() {
            handle.disarm();
        }

        self.handle = None;
        self.pending_reconnect = None;
        self.state = SessionConnectionState::Failed;
        self.set_forward_statuses(ForwardRuntimeState::Failed, Some(message.clone()));
        self.last_message = message;
    }

    pub fn mark_exited(&mut self, status: ExitReport, now: Instant) -> ReconnectDecision {
        if let Some(handle) = self.handle.as_mut() {
            handle.disarm();
        }

        self.handle = None;
        let label = self
            .forward_failure_message()
            .map(|message| format!("{message}; {}", status.label()))
            .unwrap_or_else(|| status.label());

        if self.intentional_close || (status.success && self.is_interactive()) {
            self.intentional_close = false;
            self.pending_reconnect = None;
            self.state = SessionConnectionState::Exited;
            self.set_forward_statuses(ForwardRuntimeState::Stopped, None);
            self.last_message = label;
            return ReconnectDecision::Disabled;
        }

        self.schedule_reconnect(label, now)
    }

    pub fn mark_error(&mut self, message: String, now: Instant) -> ReconnectDecision {
        if let Some(handle) = self.handle.as_mut() {
            handle.disarm();
        }

        self.handle = None;
        if let Some(hint) = forwarding_failure_hint(&message) {
            self.set_forward_statuses(ForwardRuntimeState::Failed, Some(hint));
        }

        if self.intentional_close {
            self.intentional_close = false;
            self.mark_failed(message);
            return ReconnectDecision::Disabled;
        }

        self.schedule_reconnect(message, now)
    }

    pub fn begin_manual_reconnect(&mut self) -> bool {
        if !self.state.can_manual_reconnect() {
            return false;
        }

        self.intentional_close = false;
        self.pending_reconnect = None;
        self.reconnect_scheduler.reset();
        self.state = SessionConnectionState::Connecting;
        self.set_forward_statuses(ForwardRuntimeState::Starting, None);
        self.last_message = "manual reconnect".to_string();
        true
    }

    pub fn cancel_reconnect(&mut self) -> bool {
        if self.pending_reconnect.is_none() {
            return false;
        }

        self.pending_reconnect = None;
        self.state = SessionConnectionState::Failed;
        self.set_forward_statuses(
            ForwardRuntimeState::Failed,
            Some("reconnect canceled".to_string()),
        );
        self.last_message = "reconnect canceled".to_string();
        true
    }

    pub fn reconnect_ready(&self, now: Instant) -> bool {
        self.pending_reconnect
            .is_some_and(|attempt| attempt.ready(now))
    }

    pub fn begin_reconnect_attempt(&mut self) -> Option<u32> {
        let attempt = self.pending_reconnect.take()?;
        self.state = SessionConnectionState::Connecting;
        self.set_forward_statuses(ForwardRuntimeState::Starting, None);
        self.last_message = format!("reconnect attempt {}", attempt.attempt());
        Some(attempt.attempt())
    }

    pub fn process_output(&mut self, bytes: &[u8], active: bool) {
        self.screen.process(bytes);
        self.state = SessionConnectionState::Connected;
        self.record_forward_output(bytes);

        if !active && self.is_interactive() {
            self.dirty = true;
        }
    }

    pub fn write_input(&mut self, bytes: &[u8]) -> Result<(), String> {
        let Some(handle) = self.handle.as_mut() else {
            return Err("session has no active PTY handle".to_string());
        };

        handle.write_all(bytes).map_err(|error| error.to_string())
    }

    pub fn close(&mut self) -> Result<(), String> {
        self.intentional_close = true;
        self.pending_reconnect = None;
        self.state = SessionConnectionState::Closing;
        self.set_forward_statuses(ForwardRuntimeState::Stopped, None);
        self.last_message = "closing".to_string();

        let Some(handle) = self.handle.as_mut() else {
            self.state = SessionConnectionState::Exited;
            self.last_message = "closed".to_string();
            return Ok(());
        };

        handle.close().map_err(|error| error.to_string())
    }

    pub fn resize(&mut self, viewport: Viewport) {
        self.screen.resize(viewport);

        if let Some(handle) = self.handle.as_mut()
            && let Err(error) = handle.resize(viewport)
        {
            self.last_message = error.to_string();
        }
    }

    pub fn clear_dirty(&mut self) {
        self.dirty = false;
    }

    pub fn summary(&self, active: bool) -> SessionSummary {
        SessionSummary::new(
            self.profile.name.clone(),
            self.state_label(Instant::now()),
            active,
            self.dirty,
        )
    }

    pub fn state_label(&self, now: Instant) -> String {
        match (self.state, self.pending_reconnect) {
            (SessionConnectionState::Reconnecting, Some(attempt)) => {
                let remaining = attempt.remaining(now).as_secs().saturating_add(1);
                format!("reconnecting in {remaining}s ({})", attempt.attempt())
            }
            _ => self.state.label().to_string(),
        }
    }

    fn schedule_reconnect(&mut self, reason: impl Into<String>, now: Instant) -> ReconnectDecision {
        let reason = reason.into();

        match self.reconnect_scheduler.schedule_next(now) {
            ReconnectDecision::Scheduled(attempt) => {
                let remaining = attempt.remaining(now).as_secs().saturating_add(1);
                self.pending_reconnect = Some(attempt);
                self.state = SessionConnectionState::Reconnecting;
                self.set_forward_statuses(ForwardRuntimeState::Reconnecting, Some(reason.clone()));
                self.last_message = format!(
                    "{reason}; reconnecting in {remaining}s (attempt {})",
                    attempt.attempt()
                );
                ReconnectDecision::Scheduled(attempt)
            }
            ReconnectDecision::Disabled => {
                self.pending_reconnect = None;
                self.state = SessionConnectionState::Failed;
                self.set_forward_statuses(ForwardRuntimeState::Failed, Some(reason.clone()));
                self.last_message = format!("{reason}; reconnect disabled");
                ReconnectDecision::Disabled
            }
            ReconnectDecision::Exhausted => {
                self.pending_reconnect = None;
                self.state = SessionConnectionState::Failed;
                self.set_forward_statuses(ForwardRuntimeState::Failed, Some(reason.clone()));
                self.last_message = format!("{reason}; reconnect attempts exhausted");
                ReconnectDecision::Exhausted
            }
        }
    }

    fn record_forward_output(&mut self, bytes: &[u8]) {
        if self.forward_statuses.is_empty() {
            return;
        }

        let text = String::from_utf8_lossy(bytes);
        self.forward_output_buffer.push_str(&text);

        if self.forward_output_buffer.len() > 4096 {
            let drain_to = self.forward_output_buffer.len().saturating_sub(4096);
            self.forward_output_buffer.drain(..drain_to);
        }

        if let Some(hint) = forwarding_failure_hint(&self.forward_output_buffer) {
            self.set_forward_statuses(ForwardRuntimeState::Failed, Some(hint.clone()));
            self.last_message = hint;
        }
    }

    fn set_forward_statuses(&mut self, state: ForwardRuntimeState, message: Option<String>) {
        for status in &mut self.forward_statuses {
            *status = ForwardRuntimeStatus::new(state, message.clone());
        }
    }

    fn forward_failure_message(&self) -> Option<String> {
        self.forward_statuses.iter().find_map(|status| {
            (status.state() == ForwardRuntimeState::Failed)
                .then(|| status.message().map(ToString::to_string))
                .flatten()
        })
    }
}

fn reconnect_config_for_role(profile: &Profile, role: SessionRole) -> ReconnectConfig {
    let mut reconnect = profile.reconnect.clone();

    if role.is_forwarding() {
        reconnect.enabled = true;
        reconnect.max_attempts = None;
    }

    reconnect
}
