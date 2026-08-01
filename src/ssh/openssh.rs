use std::{ffi::OsString, io::Read, thread};

use portable_pty::{CommandBuilder, native_pty_system};
use tokio::sync::mpsc::UnboundedSender;

use crate::{
    config::model::{Profile, SshOption},
    ssh::{
        backend::{
            ConnectMode, ConnectRequest, ExitReport, SessionEvent, SessionHandle, SshBackend,
            SshError,
        },
        forwarding::forward_arguments,
    },
};

const DEFAULT_CONNECT_TIMEOUT_SECONDS: &str = "60";
const DEFAULT_SERVER_ALIVE_INTERVAL_SECONDS: &str = "30";
const DEFAULT_SERVER_ALIVE_COUNT_MAX: &str = "6";

#[derive(Debug, Clone)]
pub struct OpenSshBackend {
    events: UnboundedSender<SessionEvent>,
}

impl OpenSshBackend {
    pub fn new(events: UnboundedSender<SessionEvent>) -> Self {
        Self { events }
    }
}

impl SshBackend for OpenSshBackend {
    fn connect(&self, request: ConnectRequest) -> Result<SessionHandle, SshError> {
        let pty_system = native_pty_system();
        let pair = pty_system
            .openpty(crate::terminal::pty::pty_size(request.terminal_size))
            .map_err(|error| SshError::OpenPty(error.to_string()))?;

        let mut command = CommandBuilder::new("ssh");
        command.args(build_ssh_arguments(&request.profile, request.mode));
        command.env("TERM", "xterm-256color");

        let mut child = pair
            .slave
            .spawn_command(command)
            .map_err(|error| SshError::Spawn(error.to_string()))?;
        let process_id = child.process_id();
        let killer = child.clone_killer();
        let mut reader = pair
            .master
            .try_clone_reader()
            .map_err(|error| SshError::CloneReader(error.to_string()))?;
        let writer = pair
            .master
            .take_writer()
            .map_err(|error| SshError::TakeWriter(error.to_string()))?;

        let session_id = request.session_id;
        let output_events = self.events.clone();
        thread::spawn(move || {
            let mut buffer = [0; 8192];

            loop {
                match reader.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(read) => {
                        if output_events
                            .send(SessionEvent::Output {
                                session_id,
                                bytes: buffer[..read].to_vec(),
                            })
                            .is_err()
                        {
                            break;
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(error) => {
                        let _ = output_events.send(SessionEvent::Error {
                            session_id,
                            message: error.to_string(),
                        });
                        break;
                    }
                }
            }
        });

        let exit_events = self.events.clone();
        thread::spawn(move || match child.wait() {
            Ok(status) => {
                let _ = exit_events.send(SessionEvent::Exited {
                    session_id,
                    status: ExitReport::from_status(status),
                });
            }
            Err(error) => {
                let _ = exit_events.send(SessionEvent::Error {
                    session_id,
                    message: error.to_string(),
                });
            }
        });

        Ok(SessionHandle::new(
            request.session_id,
            process_id,
            pair.master,
            writer,
            killer,
        ))
    }
}

pub fn build_ssh_arguments(profile: &Profile, mode: ConnectMode) -> Vec<OsString> {
    let mut args = Vec::new();

    args.push(OsString::from("-p"));
    args.push(OsString::from(profile.port.to_string()));

    if mode == ConnectMode::ForwardOnly {
        args.push(OsString::from("-N"));
    }

    if let Some(identity_file) = &profile.identity_file {
        args.push(OsString::from("-i"));
        args.push(identity_file.as_os_str().to_owned());
    }

    for forward in &profile.forwards {
        args.extend(forward_arguments(forward));
    }

    if !profile.forwards.is_empty() {
        args.push(OsString::from("-o"));
        args.push(OsString::from("ExitOnForwardFailure=yes"));
    }

    push_default_option(
        &mut args,
        profile,
        "ConnectTimeout",
        DEFAULT_CONNECT_TIMEOUT_SECONDS,
    );
    push_default_option(
        &mut args,
        profile,
        "ServerAliveInterval",
        DEFAULT_SERVER_ALIVE_INTERVAL_SECONDS,
    );
    push_default_option(
        &mut args,
        profile,
        "ServerAliveCountMax",
        DEFAULT_SERVER_ALIVE_COUNT_MAX,
    );

    for option in &profile.ssh_options {
        args.extend(option_arguments(option));
    }

    args.push(target_argument(profile));
    args
}

fn option_arguments(option: &SshOption) -> Vec<OsString> {
    let value = match &option.value {
        Some(value) => format!("{}={value}", option.key),
        None => option.key.clone(),
    };

    vec![OsString::from("-o"), OsString::from(value)]
}

fn push_default_option(args: &mut Vec<OsString>, profile: &Profile, key: &str, value: &str) {
    if has_ssh_option(profile, key) {
        return;
    }

    args.push(OsString::from("-o"));
    args.push(OsString::from(format!("{key}={value}")));
}

fn has_ssh_option(profile: &Profile, key: &str) -> bool {
    profile
        .ssh_options
        .iter()
        .any(|option| ssh_option_key(&option.key).eq_ignore_ascii_case(key))
}

fn ssh_option_key(option_key: &str) -> &str {
    option_key
        .split_once('=')
        .map(|(key, _)| key)
        .unwrap_or(option_key)
        .trim()
}

fn target_argument(profile: &Profile) -> OsString {
    match profile
        .username
        .as_deref()
        .filter(|username| !username.trim().is_empty())
    {
        Some(username) => OsString::from(format!("{username}@{}", profile.host)),
        None => OsString::from(profile.host.clone()),
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use crate::config::model::{ForwardRule, Profile, SshOption};

    use crate::ssh::ConnectMode;

    use super::build_ssh_arguments;

    #[test]
    fn builds_structured_ssh_arguments() {
        let mut profile = Profile::new("dev".to_string(), "dev.example.com".to_string());
        profile.username = Some("alice".to_string());
        profile.port = 2200;
        profile.ssh_options.push(SshOption {
            key: "Compression".to_string(),
            value: Some("yes".to_string()),
        });

        let args = build_ssh_arguments(&profile, ConnectMode::Interactive);

        assert_eq!(
            args,
            vec![
                OsString::from("-p"),
                OsString::from("2200"),
                OsString::from("-o"),
                OsString::from("ConnectTimeout=60"),
                OsString::from("-o"),
                OsString::from("ServerAliveInterval=30"),
                OsString::from("-o"),
                OsString::from("ServerAliveCountMax=6"),
                OsString::from("-o"),
                OsString::from("Compression=yes"),
                OsString::from("alice@dev.example.com"),
            ]
        );
    }

    #[test]
    fn renders_forwarding_arguments_when_present() {
        let mut profile = Profile::new("db".to_string(), "bastion.example.com".to_string());
        profile.forwards.push(ForwardRule::Local {
            bind_host: Some("127.0.0.1".to_string()),
            bind_port: 5433,
            target_host: "db.internal".to_string(),
            target_port: 5432,
        });

        let args = build_ssh_arguments(&profile, ConnectMode::Interactive);

        assert!(args.contains(&OsString::from("-L")));
        assert!(args.contains(&OsString::from("127.0.0.1:5433:db.internal:5432")));
        assert!(args.contains(&OsString::from("ExitOnForwardFailure=yes")));
    }

    #[test]
    fn skips_default_timeout_options_when_profile_overrides_them() {
        let mut profile = Profile::new("slow".to_string(), "slow.example.com".to_string());
        profile.ssh_options.push(SshOption {
            key: "ConnectTimeout".to_string(),
            value: Some("180".to_string()),
        });
        profile.ssh_options.push(SshOption {
            key: "ServerAliveInterval=45".to_string(),
            value: None,
        });

        let args = build_ssh_arguments(&profile, ConnectMode::Interactive);

        assert!(!args.contains(&OsString::from("ConnectTimeout=60")));
        assert!(!args.contains(&OsString::from("ServerAliveInterval=30")));
        assert!(args.contains(&OsString::from("ConnectTimeout=180")));
        assert!(args.contains(&OsString::from("ServerAliveInterval=45")));
        assert!(args.contains(&OsString::from("ServerAliveCountMax=6")));
    }

    #[test]
    fn renders_forward_only_mode_without_remote_shell() {
        let profile = Profile::new("db".to_string(), "bastion.example.com".to_string());

        let args = build_ssh_arguments(&profile, ConnectMode::ForwardOnly);

        assert!(args.contains(&OsString::from("-N")));
        assert!(args.contains(&OsString::from("bastion.example.com")));
    }
}
