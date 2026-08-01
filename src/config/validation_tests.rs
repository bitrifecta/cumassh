use crate::config::{
    model::{CumaSshConfig, ForwardRule, Profile},
    validation::validate_profile,
};

#[test]
fn rejects_missing_required_profile_fields() {
    let config = CumaSshConfig::default();
    let report = validate_profile(&Profile::new("".to_string(), "".to_string()), &config, None);

    assert!(report.has_errors());
    assert!(
        report
            .errors()
            .iter()
            .any(|error| error == "profile name is required")
    );
    assert!(
        report
            .errors()
            .iter()
            .any(|error| error == "host is required")
    );
}

#[test]
fn rejects_duplicate_names_in_same_group() {
    let mut config = CumaSshConfig::default();
    let profile = Profile::new("dev".to_string(), "dev.example.com".to_string());
    let mut duplicate = Profile::new("DEV".to_string(), "other.example.com".to_string());
    duplicate.group_id = profile.group_id;
    config.profiles.push(profile);

    let report = validate_profile(&duplicate, &config, None);

    assert!(report.has_errors());
}

#[test]
fn rejects_hosts_that_look_like_options() {
    let config = CumaSshConfig::default();
    let profile = Profile::new("bad".to_string(), "-oProxyCommand=bad".to_string());

    let report = validate_profile(&profile, &config, None);

    assert!(report.has_errors());
    assert!(
        report
            .errors()
            .iter()
            .any(|error| error == "host must not start with '-'")
    );
}

#[test]
fn rejects_invalid_reconnect_policy() {
    let config = CumaSshConfig::default();
    let mut profile = Profile::new("bad".to_string(), "bad.example.com".to_string());
    profile.reconnect.enabled = true;
    profile.reconnect.max_attempts = Some(0);
    profile.reconnect.initial_delay_ms = 0;
    profile.reconnect.max_delay_ms = 10;
    profile.reconnect.backoff_multiplier = 0.5;

    let report = validate_profile(&profile, &config, None);

    assert!(report.has_errors());
}

#[test]
fn rejects_invalid_forwarding_rules() {
    let config = CumaSshConfig::default();
    let mut profile = Profile::new("bad".to_string(), "bastion.example.com".to_string());
    profile.forwards.push(ForwardRule::Local {
        bind_host: Some("127.0.0.1".to_string()),
        bind_port: 0,
        target_host: String::new(),
        target_port: 0,
    });

    let report = validate_profile(&profile, &config, None);

    assert!(report.has_errors());
    assert!(
        report
            .errors()
            .iter()
            .any(|error| error.contains("forwarding bind port of 0"))
    );
    assert!(
        report
            .errors()
            .iter()
            .any(|error| error.contains("forwarding target without a host"))
    );
}

#[test]
fn rejects_duplicate_local_forward_binds() {
    let config = CumaSshConfig::default();
    let mut profile = Profile::new("bad".to_string(), "bastion.example.com".to_string());
    profile.forwards.push(ForwardRule::Local {
        bind_host: Some("127.0.0.1".to_string()),
        bind_port: 5433,
        target_host: "db.internal".to_string(),
        target_port: 5432,
    });
    profile.forwards.push(ForwardRule::Dynamic {
        bind_host: Some("127.0.0.1".to_string()),
        bind_port: 5433,
    });

    let report = validate_profile(&profile, &config, None);

    assert!(report.has_errors());
    assert!(
        report
            .errors()
            .iter()
            .any(|error| error.contains("same bind address and port"))
    );
}
