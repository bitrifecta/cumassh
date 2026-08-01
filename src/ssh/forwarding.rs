use std::ffi::OsString;

use crate::config::model::ForwardRule;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForwardRuntimeState {
    Configured,
    Starting,
    Active,
    Reconnecting,
    Failed,
    Stopped,
}

impl ForwardRuntimeState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Configured => "configured",
            Self::Starting => "starting",
            Self::Active => "active",
            Self::Reconnecting => "reconnecting",
            Self::Failed => "failed",
            Self::Stopped => "stopped",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForwardRuntimeStatus {
    state: ForwardRuntimeState,
    message: Option<String>,
}

impl ForwardRuntimeStatus {
    pub fn new(state: ForwardRuntimeState, message: Option<String>) -> Self {
        Self { state, message }
    }

    pub fn configured() -> Self {
        Self::new(ForwardRuntimeState::Configured, None)
    }

    pub fn state(&self) -> ForwardRuntimeState {
        self.state
    }

    pub fn label(&self) -> &'static str {
        self.state.label()
    }

    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }
}

pub fn direction_label(forward: &ForwardRule) -> &'static str {
    match forward {
        ForwardRule::Local { .. } => "local",
        ForwardRule::Remote { .. } => "remote",
        ForwardRule::Dynamic { .. } => "dynamic",
    }
}

pub fn bind_endpoint(forward: &ForwardRule) -> String {
    match forward {
        ForwardRule::Local {
            bind_host,
            bind_port,
            ..
        }
        | ForwardRule::Remote {
            bind_host,
            bind_port,
            ..
        }
        | ForwardRule::Dynamic {
            bind_host,
            bind_port,
        } => format!("{}:{bind_port}", bind_host_label(bind_host)),
    }
}

pub fn target_endpoint(forward: &ForwardRule) -> String {
    match forward {
        ForwardRule::Local {
            target_host,
            target_port,
            ..
        }
        | ForwardRule::Remote {
            target_host,
            target_port,
            ..
        } => format!("{}:{target_port}", target_host.trim()),
        ForwardRule::Dynamic { .. } => "SOCKS".to_string(),
    }
}

pub fn rule_summary(forward: &ForwardRule) -> String {
    match forward {
        ForwardRule::Local { .. } => {
            format!("{} -> {}", bind_endpoint(forward), target_endpoint(forward))
        }
        ForwardRule::Remote { .. } => {
            format!("{} <- {}", bind_endpoint(forward), target_endpoint(forward))
        }
        ForwardRule::Dynamic { .. } => format!("{} SOCKS", bind_endpoint(forward)),
    }
}

pub fn forward_arguments(forward: &ForwardRule) -> [OsString; 2] {
    match forward {
        ForwardRule::Local {
            bind_host,
            bind_port,
            target_host,
            target_port,
        } => [
            OsString::from("-L"),
            OsString::from(format!(
                "{}{}:{}:{}",
                bind_prefix(bind_host),
                bind_port,
                target_host.trim(),
                target_port
            )),
        ],
        ForwardRule::Remote {
            bind_host,
            bind_port,
            target_host,
            target_port,
        } => [
            OsString::from("-R"),
            OsString::from(format!(
                "{}{}:{}:{}",
                bind_prefix(bind_host),
                bind_port,
                target_host.trim(),
                target_port
            )),
        ],
        ForwardRule::Dynamic {
            bind_host,
            bind_port,
        } => [
            OsString::from("-D"),
            OsString::from(format!("{}{}", bind_prefix(bind_host), bind_port)),
        ],
    }
}

pub fn forwarding_failure_hint(text: &str) -> Option<String> {
    let normalized = text.to_ascii_lowercase();

    if normalized.contains("administratively prohibited")
        || normalized.contains("remote port forwarding failed")
    {
        return Some("forwarding failed: server rejected the forwarding request".to_string());
    }

    if normalized.contains("address already in use")
        || normalized.contains("cannot listen to port")
        || normalized.contains("could not request local forwarding")
        || normalized.contains("port forwarding failed")
    {
        return Some("forwarding failed: bind address or port is unavailable".to_string());
    }

    if normalized.contains("permission denied") && normalized.contains("forward") {
        return Some("forwarding failed: permission denied while binding".to_string());
    }

    None
}

fn bind_host_label(bind_host: &Option<String>) -> String {
    bind_host
        .as_deref()
        .map(str::trim)
        .filter(|host| !host.is_empty())
        .unwrap_or("localhost")
        .to_string()
}

fn bind_prefix(bind_host: &Option<String>) -> String {
    bind_host
        .as_deref()
        .map(str::trim)
        .filter(|host| !host.is_empty())
        .map(|host| format!("{host}:"))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use super::{forward_arguments, forwarding_failure_hint, rule_summary};
    use crate::config::model::ForwardRule;

    #[test]
    fn renders_local_forwarding_arguments() {
        let forward = ForwardRule::Local {
            bind_host: Some("127.0.0.1".to_string()),
            bind_port: 5433,
            target_host: "db.internal".to_string(),
            target_port: 5432,
        };

        assert_eq!(
            forward_arguments(&forward),
            [
                OsString::from("-L"),
                OsString::from("127.0.0.1:5433:db.internal:5432")
            ]
        );
        assert_eq!(rule_summary(&forward), "127.0.0.1:5433 -> db.internal:5432");
    }

    #[test]
    fn renders_remote_forwarding_arguments() {
        let forward = ForwardRule::Remote {
            bind_host: None,
            bind_port: 8080,
            target_host: "127.0.0.1".to_string(),
            target_port: 3000,
        };

        assert_eq!(
            forward_arguments(&forward),
            [OsString::from("-R"), OsString::from("8080:127.0.0.1:3000")]
        );
        assert_eq!(rule_summary(&forward), "localhost:8080 <- 127.0.0.1:3000");
    }

    #[test]
    fn renders_dynamic_forwarding_arguments() {
        let forward = ForwardRule::Dynamic {
            bind_host: Some("127.0.0.1".to_string()),
            bind_port: 1080,
        };

        assert_eq!(
            forward_arguments(&forward),
            [OsString::from("-D"), OsString::from("127.0.0.1:1080")]
        );
        assert_eq!(rule_summary(&forward), "127.0.0.1:1080 SOCKS");
    }

    #[test]
    fn detects_common_forwarding_failures() {
        assert_eq!(
            forwarding_failure_hint(
                "bind [127.0.0.1]:5432: Address already in use\r\nCould not request local forwarding."
            )
            .as_deref(),
            Some("forwarding failed: bind address or port is unavailable")
        );
        assert_eq!(
            forwarding_failure_hint("Warning: remote port forwarding failed for listen port 8080")
                .as_deref(),
            Some("forwarding failed: server rejected the forwarding request")
        );
    }
}
