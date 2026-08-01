use std::time::{Duration, Instant};

use crate::{
    app::sessions::{Session, SessionConnectionState},
    config::model::Profile,
    ssh::{ExitReport, ReconnectDecision},
    terminal::Viewport,
};

#[test]
fn unexpected_failure_schedules_reconnect_when_enabled() {
    let mut profile = Profile::new("dev".to_string(), "dev.example.com".to_string());
    profile.reconnect.enabled = true;
    profile.reconnect.initial_delay_ms = 250;
    let mut session = Session::connecting(profile.id, profile, Viewport::default());

    let decision = session.mark_error("network dropped".to_string(), Instant::now());

    assert!(matches!(decision, ReconnectDecision::Scheduled(_)));
    assert_eq!(session.state(), SessionConnectionState::Reconnecting);
}

#[test]
fn forwarding_session_reconnects_until_manually_stopped() {
    let profile = Profile::new("tunnel".to_string(), "bastion.example.com".to_string());
    assert!(!profile.reconnect.enabled);
    let mut session = Session::forwarding(profile.id, profile, Viewport::default());

    let decision = session.mark_error("network dropped".to_string(), Instant::now());

    assert!(matches!(decision, ReconnectDecision::Scheduled(_)));
    assert_eq!(session.state(), SessionConnectionState::Reconnecting);
}

#[test]
fn forwarding_session_reconnects_after_successful_exit() {
    let profile = Profile::new("tunnel".to_string(), "bastion.example.com".to_string());
    let mut session = Session::forwarding(profile.id, profile, Viewport::default());

    let decision = session.mark_exited(successful_exit(), Instant::now());

    assert!(matches!(decision, ReconnectDecision::Scheduled(_)));
    assert_eq!(session.state(), SessionConnectionState::Reconnecting);
}

#[test]
fn manually_stopped_forwarding_session_does_not_reconnect() {
    let profile = Profile::new("tunnel".to_string(), "bastion.example.com".to_string());
    let mut session = Session::forwarding(profile.id, profile, Viewport::default());

    session.close().expect("close without handle is ok");
    let decision = session.mark_exited(failed_exit(), Instant::now());

    assert_eq!(decision, ReconnectDecision::Disabled);
    assert_eq!(session.state(), SessionConnectionState::Exited);
}

#[test]
fn successful_exit_does_not_auto_reconnect() {
    let mut profile = Profile::new("dev".to_string(), "dev.example.com".to_string());
    profile.reconnect.enabled = true;
    let mut session = Session::connecting(profile.id, profile, Viewport::default());

    let decision = session.mark_exited(successful_exit(), Instant::now());

    assert_eq!(decision, ReconnectDecision::Disabled);
    assert_eq!(session.state(), SessionConnectionState::Exited);
}

#[test]
fn pending_reconnect_becomes_ready_after_due_time() {
    let mut profile = Profile::new("dev".to_string(), "dev.example.com".to_string());
    profile.reconnect.enabled = true;
    profile.reconnect.initial_delay_ms = 100;
    let now = Instant::now();
    let mut session = Session::connecting(profile.id, profile, Viewport::default());

    session.mark_error("network dropped".to_string(), now);

    assert!(!session.reconnect_ready(now + Duration::from_millis(99)));
    assert!(session.reconnect_ready(now + Duration::from_millis(100)));
}

fn successful_exit() -> ExitReport {
    ExitReport {
        code: 0,
        signal: None,
        success: true,
    }
}

fn failed_exit() -> ExitReport {
    ExitReport {
        code: 255,
        signal: None,
        success: false,
    }
}
