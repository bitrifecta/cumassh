#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionConnectionState {
    Connecting,
    Connected,
    Reconnecting,
    Exited,
    Failed,
    Closing,
}

impl SessionConnectionState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Connecting => "connecting",
            Self::Connected => "connected",
            Self::Reconnecting => "reconnecting",
            Self::Exited => "exited",
            Self::Failed => "failed",
            Self::Closing => "closing",
        }
    }

    pub fn accepts_input(self) -> bool {
        matches!(self, Self::Connecting | Self::Connected)
    }

    pub fn can_manual_reconnect(self) -> bool {
        matches!(self, Self::Exited | Self::Failed | Self::Reconnecting)
    }

    pub fn is_active_or_pending(self) -> bool {
        matches!(
            self,
            Self::Connecting | Self::Connected | Self::Reconnecting | Self::Closing
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionRole {
    Interactive,
    Forwarding,
}

impl SessionRole {
    pub fn is_interactive(self) -> bool {
        self == Self::Interactive
    }

    pub fn is_forwarding(self) -> bool {
        self == Self::Forwarding
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionSummary {
    name: String,
    state: String,
    active: bool,
    dirty: bool,
}

impl SessionSummary {
    pub(super) fn new(name: String, state: String, active: bool, dirty: bool) -> Self {
        Self {
            name,
            state,
            active,
            dirty,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn state(&self) -> &str {
        &self.state
    }

    pub fn active(&self) -> bool {
        self.active
    }

    pub fn dirty(&self) -> bool {
        self.dirty
    }
}
