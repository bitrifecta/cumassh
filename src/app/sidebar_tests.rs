use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{
    app::{App, FocusArea, actions::Action, events::AppEvent, sessions::Session},
    config::model::Profile,
    terminal::Viewport,
};

#[test]
fn ctrl_b_toggles_profile_sidebar_and_moves_hidden_focus() {
    let mut app = App::new();
    assert_eq!(app.focus(), FocusArea::Hosts);

    app.dispatch(Action::ToggleProfileSidebar);

    assert!(!app.profile_sidebar_visible());
    assert_eq!(app.focus(), FocusArea::Sessions);
    assert_eq!(app.status_message(), "profile sidebar hidden");

    app.dispatch(Action::ToggleProfileSidebar);

    assert!(app.profile_sidebar_visible());
    assert_eq!(app.status_message(), "profile sidebar shown");
}

#[test]
fn focus_cycle_skips_hidden_profile_sidebar() {
    let mut app = App::new();
    app.dispatch(Action::ToggleProfileSidebar);
    app.dispatch(Action::FocusPrevious);

    assert_eq!(app.focus(), FocusArea::Forwarding);

    app.dispatch(Action::FocusPrevious);

    assert_eq!(app.focus(), FocusArea::Status);
}

#[test]
fn ctrl_b_works_while_terminal_session_has_focus() {
    let mut app = App::new();
    add_session(&mut app, "dev");

    app.handle_event(AppEvent::Key(KeyEvent::new(
        KeyCode::Char('b'),
        KeyModifiers::CONTROL,
    )));

    assert!(!app.profile_sidebar_visible());
    assert_eq!(app.focus(), FocusArea::Sessions);
}

fn add_session(app: &mut App, name: &str) {
    let profile = Profile::new(name.to_string(), format!("{name}.example.com"));
    app.sessions.push(Session::connecting(
        profile.id,
        profile,
        Viewport::new(40, 5),
    ));
    app.active_session = Some(app.sessions.len() - 1);
    app.focus = FocusArea::Sessions;
}
