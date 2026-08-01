use tokio::sync::mpsc::unbounded_channel;
use uuid::Uuid;

use crate::{
    app::{
        App,
        actions::Action,
        forwarding_form::{ForwardDirection, ForwardDraft},
    },
    config::{
        ConfigStatus, ConfigStore,
        model::{CumaSshConfig, ForwardRule, Profile},
    },
};

#[test]
fn forward_form_builds_dynamic_rule_without_target() {
    let mut draft = ForwardDraft::blank();
    draft.direction = ForwardDirection::Dynamic;
    draft.bind_port = "1080".to_string();

    assert_eq!(
        draft.to_rule().expect("valid dynamic rule"),
        ForwardRule::Dynamic {
            bind_host: Some("127.0.0.1".to_string()),
            bind_port: 1080
        }
    );
}

#[test]
fn add_forward_form_persists_rule() {
    let path = test_config_path("forward-add");
    let store = ConfigStore::new(path.clone());
    let mut config = CumaSshConfig::default();
    config.profiles.push(Profile::new(
        "bastion".to_string(),
        "bastion.example.com".to_string(),
    ));
    let (session_events, _session_receiver) = unbounded_channel();
    let mut app = App::from_loaded_config(
        store,
        config,
        ConfigStatus::new(path.clone(), 1, true, false),
        session_events,
    );

    app.dispatch(Action::CreateForwardRule);
    app.dispatch(Action::NextField);
    app.dispatch(Action::NextField);
    type_text(&mut app, "5433");
    app.dispatch(Action::NextField);
    type_text(&mut app, "db.internal");
    app.dispatch(Action::NextField);
    type_text(&mut app, "5432");
    app.dispatch(Action::SubmitModal);

    let profile = app.selected_profile().expect("profile still selected");
    assert_eq!(profile.forwards.len(), 1);
    assert!(matches!(profile.forwards[0], ForwardRule::Local { .. }));
    let _ = std::fs::remove_file(path);
}

fn type_text(app: &mut App, text: &str) {
    for character in text.chars() {
        app.dispatch(Action::InputChar(character));
    }
}

fn test_config_path(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("cumassh-{name}-{}.toml", Uuid::new_v4()))
}
