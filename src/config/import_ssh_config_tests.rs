use crate::config::{
    import_ssh_config::preview_ssh_config,
    model::{ForwardRule, SshOption},
};

#[test]
fn previews_basic_hosts_and_forwards() {
    let preview = preview_ssh_config(
        r#"
Host bastion
  HostName bastion.example.com
  User alice
  Port 2200
  IdentityFile ~/.ssh/id_ed25519
  ProxyJump jump.example.com
  LocalForward 127.0.0.1:5433 db.internal:5432
  RemoteForward 8080 127.0.0.1:3000
  DynamicForward 127.0.0.1:1080
"#,
    );

    assert_eq!(preview.import_count(), 1);
    let profile = preview.imports()[0].profile();
    assert_eq!(profile.name, "bastion");
    assert_eq!(profile.host, "bastion.example.com");
    assert_eq!(profile.username.as_deref(), Some("alice"));
    assert_eq!(profile.port, 2200);
    assert_eq!(
        profile.ssh_options,
        vec![SshOption {
            key: "ProxyJump".to_string(),
            value: Some("jump.example.com".to_string())
        }]
    );
    assert!(matches!(
        profile.forwards[0],
        ForwardRule::Local {
            bind_port: 5433,
            target_port: 5432,
            ..
        }
    ));
    assert!(matches!(
        profile.forwards[1],
        ForwardRule::Remote {
            bind_port: 8080,
            target_port: 3000,
            ..
        }
    ));
    assert!(matches!(
        profile.forwards[2],
        ForwardRule::Dynamic {
            bind_port: 1080,
            ..
        }
    ));
}

#[test]
fn skips_pattern_only_hosts() {
    let preview = preview_ssh_config(
        r#"
Host *.internal !blocked
  User root
"#,
    );

    assert_eq!(preview.import_count(), 0);
    assert_eq!(preview.skipped().len(), 1);
}

#[test]
fn skips_proxy_command_for_safety() {
    let preview = preview_ssh_config(
        r#"
Host risky
  HostName risky.example.com
  ProxyCommand nc %h %p
"#,
    );

    assert_eq!(preview.import_count(), 1);
    assert!(
        preview.imports()[0]
            .warnings()
            .iter()
            .any(|warning| warning.contains("ProxyCommand"))
    );
}

#[test]
fn supports_key_equals_value_lines() {
    let preview = preview_ssh_config(
        r#"
Host=dev
HostName=dev.example.com
User=alice
"#,
    );

    assert_eq!(preview.import_count(), 1);
    assert_eq!(preview.imports()[0].profile().host, "dev.example.com");
}
