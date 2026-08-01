use tokio::sync::mpsc::unbounded_channel;
use uuid::Uuid;

use crate::{
    app::{App, FocusArea, Modal, actions::Action},
    config::{
        ConfigStatus, ConfigStore,
        model::{CumaSshConfig, ForwardRule, Profile},
    },
};

#[test]
fn explicit_profile_edit_works_while_forwarding_is_focused() {
    let mut app = app_with_profile(profile_with_forward());
    app.focus = FocusArea::Forwarding;

    app.dispatch(Action::EditSelectedHostProfile);

    assert_eq!(app.modal(), Some(Modal::ProfileForm));
    assert_eq!(app.status_message(), "editing profile bastion");
}

#[test]
fn explicit_profile_delete_works_while_forwarding_is_focused() {
    let mut app = app_with_profile(profile_with_forward());
    app.focus = FocusArea::Forwarding;

    app.dispatch(Action::AskDeleteSelectedHostProfile);

    assert_eq!(app.modal(), Some(Modal::ConfirmDelete));
    assert_eq!(app.status_message(), "confirm delete bastion");
}

#[test]
fn enter_on_forwarding_without_rules_does_not_open_terminal_session() {
    let mut app = app_with_profile(Profile::new(
        "plain".to_string(),
        "plain.example.com".to_string(),
    ));
    app.focus = FocusArea::Forwarding;

    app.dispatch(Action::OpenSelected);

    assert!(app.sessions.is_empty());
    assert_eq!(app.status_message(), "plain has no forwarding rules");
}

fn app_with_profile(profile: Profile) -> App {
    let path = std::env::temp_dir().join(format!("cumassh-profile-action-{}.toml", Uuid::new_v4()));
    let store = ConfigStore::new(path.clone());
    let mut config = CumaSshConfig::default();
    config.profiles.push(profile);
    let (session_events, _session_receiver) = unbounded_channel();

    App::from_loaded_config(
        store,
        config,
        ConfigStatus::new(path, 1, true, false),
        session_events,
    )
}

fn profile_with_forward() -> Profile {
    let mut profile = Profile::new("bastion".to_string(), "bastion.example.com".to_string());
    profile.forwards.push(ForwardRule::Dynamic {
        bind_host: Some("127.0.0.1".to_string()),
        bind_port: 1080,
    });
    profile
}
