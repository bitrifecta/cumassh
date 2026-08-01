use std::fs;

use tokio::sync::mpsc::unbounded_channel;
use uuid::Uuid;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{App, FocusArea, Modal, actions::Action, sessions::Session};
use crate::config::{
    ConfigStore,
    import_ssh_config::preview_ssh_config,
    model::{CumaSshConfig, Profile},
};

#[test]
fn focus_cycles_forward_and_backward() {
    let mut app = App::new();

    app.dispatch(Action::FocusNext);
    assert_eq!(app.focus(), FocusArea::Forwarding);

    app.dispatch(Action::FocusNext);
    assert_eq!(app.focus(), FocusArea::Sessions);

    app.dispatch(Action::FocusNext);
    assert_eq!(app.focus(), FocusArea::Status);

    app.dispatch(Action::FocusNext);
    assert_eq!(app.focus(), FocusArea::Hosts);

    app.dispatch(Action::FocusPrevious);
    assert_eq!(app.focus(), FocusArea::Status);

    app.dispatch(Action::FocusPrevious);
    assert_eq!(app.focus(), FocusArea::Sessions);
}

#[test]
fn modal_can_open_and_close() {
    let mut app = App::new();

    app.dispatch(Action::OpenHelp);
    assert_eq!(app.modal(), Some(Modal::Help));

    app.dispatch(Action::CancelModal);
    assert_eq!(app.modal(), None);
}

#[test]
fn command_palette_executes_filtered_command() {
    let mut app = App::new();

    app.dispatch(Action::OpenCommandPalette);
    type_text(&mut app, "diag");
    app.dispatch(Action::SubmitModal);

    assert_eq!(app.modal(), Some(Modal::Diagnostics));
}

#[test]
fn quit_requires_confirmation_when_session_is_active() {
    let mut app = App::new();
    let profile = Profile::new("dev".to_string(), "dev.example.com".to_string());
    app.sessions.push(Session::connecting(
        profile.id,
        profile,
        crate::terminal::Viewport::default(),
    ));

    app.dispatch(Action::Quit);
    assert_eq!(app.modal(), Some(Modal::ConfirmQuit));
    assert!(!app.should_quit());

    app.dispatch(Action::ConfirmQuit);
    assert!(app.should_quit());
}

#[test]
fn empty_profile_navigation_is_stable() {
    let mut app = App::new();

    app.dispatch(Action::MoveSelectionDown);
    assert_eq!(app.selected_profile_index(), None);
    assert_eq!(app.status_message(), "no profiles available");
}

#[test]
fn profile_navigation_stays_in_bounds() {
    let config = config_with_profiles([
        Profile::new("dev".to_string(), "dev.example.com".to_string()),
        Profile::new("prod".to_string(), "prod.example.com".to_string()),
    ]);
    let mut app = app_with_config(config);

    app.dispatch(Action::MoveSelectionDown);
    assert_eq!(app.selected_profile_index(), Some(1));

    app.dispatch(Action::MoveSelectionDown);
    assert_eq!(app.selected_profile_index(), Some(1));

    app.dispatch(Action::MoveSelectionUp);
    assert_eq!(app.selected_profile_index(), Some(0));

    app.dispatch(Action::MoveSelectionUp);
    assert_eq!(app.selected_profile_index(), Some(0));
}

#[test]
fn search_filters_profiles_by_name_host_group_and_tags() {
    let mut config = CumaSshConfig::default();
    let group_id = config.ensure_group("Production");
    let mut dev = Profile::new("dev".to_string(), "dev.example.com".to_string());
    dev.tags = vec!["rust".to_string()];
    let mut prod = Profile::new("api".to_string(), "api.internal".to_string());
    prod.group_id = group_id;
    config.profiles.push(dev);
    config.profiles.push(prod);

    let mut app = app_with_config(config);
    app.dispatch(Action::OpenSearch);
    for character in "production".chars() {
        app.dispatch(Action::InputChar(character));
    }

    let items = app.profile_items();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].name(), "api");
}

#[test]
fn create_profile_form_persists_profile() {
    let path = test_config_path("app-create");
    let store = ConfigStore::new(path.clone());
    let (session_events, _session_receiver) = unbounded_channel();
    let mut app = App::from_loaded_config(
        store,
        CumaSshConfig::default(),
        crate::config::ConfigStatus::new(path.clone(), 0, true, true),
        session_events,
    );

    app.dispatch(Action::CreateProfile);
    type_text(&mut app, "dev");
    app.dispatch(Action::NextField);
    type_text(&mut app, "dev.example.com");
    app.dispatch(Action::SubmitModal);

    assert_eq!(app.total_profile_count(), 1);
    assert_eq!(app.modal(), None);
    assert!(path.exists());
    let _ = fs::remove_file(path);
}

#[test]
fn import_preview_saves_new_profiles_and_skips_duplicates() {
    let path = test_config_path("app-import");
    let store = ConfigStore::new(path.clone());
    let mut config = CumaSshConfig::default();
    config.profiles.push(Profile::new(
        "dev".to_string(),
        "dev.example.com".to_string(),
    ));
    let (session_events, _session_receiver) = unbounded_channel();
    let mut app = App::from_loaded_config(
        store,
        config,
        crate::config::ConfigStatus::new(path.clone(), 1, true, false),
        session_events,
    );
    app.import_preview = Some(preview_ssh_config(
        r#"
Host dev
  HostName duplicate.example.com

Host prod
  HostName prod.example.com
  User deploy
"#,
    ));
    app.modal = Some(Modal::ImportPreview);

    app.dispatch(Action::SubmitModal);

    assert_eq!(app.total_profile_count(), 2);
    assert!(
        app.config
            .profiles
            .iter()
            .any(|profile| profile.name == "prod")
    );
    assert!(app.status_message().contains("skipped 1"));
    let _ = fs::remove_file(path);
}

#[test]
fn session_prefix_moves_focus_while_session_accepts_input() {
    let mut app = App::new();
    add_session(&mut app, "dev");

    app.handle_event(crate::app::events::AppEvent::Key(key_with_mods(
        KeyCode::Char('t'),
        KeyModifiers::CONTROL,
    )));
    app.handle_event(crate::app::events::AppEvent::Key(key(KeyCode::Char('p'))));

    assert_eq!(app.focus(), FocusArea::Hosts);
}

#[test]
fn session_prefix_switches_session_tabs() {
    let mut app = App::new();
    add_session(&mut app, "dev");
    add_session(&mut app, "prod");
    app.active_session = Some(1);

    app.handle_event(crate::app::events::AppEvent::Key(key_with_mods(
        KeyCode::Char('t'),
        KeyModifiers::CONTROL,
    )));
    app.handle_event(crate::app::events::AppEvent::Key(key(KeyCode::Left)));

    assert_eq!(app.active_session, Some(0));
}

#[test]
fn session_switcher_selects_interactive_session() {
    let mut app = App::new();
    add_session(&mut app, "dev");
    add_session(&mut app, "prod");
    app.active_session = Some(0);

    app.dispatch(Action::OpenSessionSwitcher);
    assert_eq!(app.modal(), Some(Modal::SessionSwitcher));

    app.dispatch(Action::NextField);
    app.dispatch(Action::SubmitModal);

    assert_eq!(app.active_session, Some(1));
    assert_eq!(app.focus(), FocusArea::Sessions);
    assert_eq!(app.modal(), None);
}

#[test]
fn session_prefix_opens_session_switcher() {
    let mut app = App::new();
    add_session(&mut app, "dev");

    app.handle_event(crate::app::events::AppEvent::Key(key_with_mods(
        KeyCode::Char('t'),
        KeyModifiers::CONTROL,
    )));
    app.handle_event(crate::app::events::AppEvent::Key(key(KeyCode::Char('o'))));

    assert_eq!(app.modal(), Some(Modal::SessionSwitcher));
}

#[test]
fn alt_o_opens_session_switcher_while_session_accepts_input() {
    let mut app = App::new();
    add_session(&mut app, "dev");

    app.handle_event(crate::app::events::AppEvent::Key(key_with_mods(
        KeyCode::Char('o'),
        KeyModifiers::ALT,
    )));

    assert_eq!(app.modal(), Some(Modal::SessionSwitcher));
}

#[test]
fn forwarding_sessions_are_hidden_from_terminal_tabs() {
    let mut app = App::new();
    let profile = Profile::new("tunnel".to_string(), "bastion.example.com".to_string());

    app.sessions.push(Session::forwarding(
        profile.id,
        profile,
        crate::terminal::Viewport::default(),
    ));
    app.active_session = Some(0);

    assert!(app.session_summaries().is_empty());
    assert_eq!(app.active_session_count(), 0);
    assert!(app.active_session().is_none());

    app.dispatch(Action::OpenSessionSwitcher);
    assert_eq!(app.modal(), None);
    assert_eq!(app.status_message(), "no terminal sessions open");
}

#[test]
fn session_prefix_scrolls_terminal_scrollback() {
    let mut app = App::new();
    add_session(&mut app, "dev");
    let session = app.sessions.last_mut().expect("session exists");

    for index in 0..50 {
        session.process_output(format!("line {index}\r\n").as_bytes(), true);
    }

    app.handle_event(crate::app::events::AppEvent::Key(key_with_mods(
        KeyCode::Char('t'),
        KeyModifiers::CONTROL,
    )));
    app.handle_event(crate::app::events::AppEvent::Key(key(KeyCode::PageUp)));

    let session = app.active_session().expect("active session exists");
    assert!(session.screen().scrollback() > 0);
}

#[test]
fn mouse_scroll_moves_terminal_scrollback() {
    let mut app = App::new();
    add_session(&mut app, "dev");
    let session = app.sessions.last_mut().expect("session exists");

    for index in 0..50 {
        session.process_output(format!("line {index}\r\n").as_bytes(), true);
    }

    app.handle_event(crate::app::events::AppEvent::MouseScroll(
        crate::app::events::MouseScrollDirection::Up,
    ));

    let session = app.active_session().expect("active session exists");
    assert!(session.screen().scrollback() > 0);
}

fn config_with_profiles<const N: usize>(profiles: [Profile; N]) -> CumaSshConfig {
    let mut config = CumaSshConfig::default();
    config.profiles.extend(profiles);
    config
}

fn app_with_config(config: CumaSshConfig) -> App {
    let path = test_config_path("app-state");
    let store = ConfigStore::new(path.clone());
    let profile_count = config.profiles.len();
    let (session_events, _session_receiver) = unbounded_channel();
    App::from_loaded_config(
        store,
        config,
        crate::config::ConfigStatus::new(path, profile_count, true, false),
        session_events,
    )
}

fn type_text(app: &mut App, text: &str) {
    for character in text.chars() {
        app.dispatch(Action::InputChar(character));
    }
}

fn add_session(app: &mut App, name: &str) {
    let profile = Profile::new(name.to_string(), format!("{name}.example.com"));
    app.sessions.push(Session::connecting(
        profile.id,
        profile,
        crate::terminal::Viewport::new(40, 5),
    ));
    app.active_session = Some(app.sessions.len() - 1);
    app.focus = FocusArea::Sessions;
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn key_with_mods(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent::new(code, modifiers)
}

fn test_config_path(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("cumassh-{name}-{}.toml", Uuid::new_v4()))
}
