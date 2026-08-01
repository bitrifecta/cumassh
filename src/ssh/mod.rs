pub mod backend;
pub mod forwarding;
pub mod openssh;
pub mod reconnect;

pub use backend::{
    ConnectMode, ConnectRequest, ExitReport, SessionEvent, SessionHandle, SessionId, SshBackend,
};
pub use forwarding::{
    ForwardRuntimeState, ForwardRuntimeStatus, bind_endpoint, direction_label,
    forwarding_failure_hint, rule_summary,
};
pub use openssh::OpenSshBackend;
pub use reconnect::{ReconnectAttempt, ReconnectDecision, ReconnectScheduler};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendMode {
    Active,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackendStatus {
    name: &'static str,
    mode: BackendMode,
}

impl BackendStatus {
    pub fn openssh_pty() -> Self {
        Self {
            name: "openssh-pty",
            mode: BackendMode::Active,
        }
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    pub fn mode_label(&self) -> &'static str {
        match self.mode {
            BackendMode::Active => "active",
        }
    }
}
