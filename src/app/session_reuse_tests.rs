use tokio::sync::mpsc::unbounded_channel;
use uuid::Uuid;

use crate::{
    app::{App, FocusArea, actions::Action, sessions::Session},
    config::{
        ConfigStatus, ConfigStore,
        model::{CumaSshConfig, Profile},
    },
    terminal::Viewport,
};

#[test]
fn enter_reuses_existing_interactive_profile_session() {
    let profile = Profile::new("dev".to_string(), "dev.example.com".to_string());
    let mut app = app_with_profile(profile.clone());
    app.sessions.push(Session::connecting(
        profile.id,
        profile,
        Viewport::new(80, 20),
    ));
    app.active_session = None;

    app.dispatch(Action::OpenSelected);

    assert_eq!(app.sessions.len(), 1);
    assert_eq!(app.active_session, Some(0));
    assert_eq!(app.focus(), FocusArea::Sessions);
    assert_eq!(app.status_message(), "active session dev");
}

fn app_with_profile(profile: Profile) -> App {
    let path = std::env::temp_dir().join(format!("cumassh-session-reuse-{}.toml", Uuid::new_v4()));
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
