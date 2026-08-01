use std::{io, path::Path};

const SENSITIVE_KEYS: &[&str] = &[
    "password",
    "passphrase",
    "secret",
    "token",
    "private_key",
    "identity_agent",
];

pub fn sanitize_text(input: &str) -> String {
    input
        .split_whitespace()
        .map(sanitize_token)
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn apply_config_file_permissions(path: &Path) -> io::Result<()> {
    apply_restrictive_file_permissions(path)
}

pub fn config_file_permission_warning(path: &Path) -> Option<String> {
    world_or_group_readable_warning(path, "config file")
}

pub fn identity_file_permission_warning(path: &Path) -> Option<String> {
    world_or_group_readable_warning(path, "identity file")
}

#[cfg(unix)]
fn apply_restrictive_file_permissions(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let permissions = std::fs::Permissions::from_mode(0o600);
    std::fs::set_permissions(path, permissions)
}

#[cfg(not(unix))]
fn apply_restrictive_file_permissions(_path: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(unix)]
fn world_or_group_readable_warning(path: &Path, label: &str) -> Option<String> {
    use std::os::unix::fs::PermissionsExt;

    let metadata = std::fs::metadata(path).ok()?;
    let mode = metadata.permissions().mode();

    if mode & 0o077 != 0 {
        Some(format!(
            "{label} has group/world permissions; recommended mode is 0600: {}",
            path.display()
        ))
    } else {
        None
    }
}

#[cfg(not(unix))]
fn world_or_group_readable_warning(_path: &Path, _label: &str) -> Option<String> {
    None
}

fn sanitize_token(token: &str) -> String {
    let lower = token.to_ascii_lowercase();

    if SENSITIVE_KEYS.iter().any(|key| lower.starts_with(key)) {
        if let Some((key, _value)) = token.split_once('=') {
            return format!("{key}=<redacted>");
        }

        if let Some((key, _value)) = token.split_once(':') {
            return format!("{key}:<redacted>");
        }

        return "<redacted>".to_string();
    }

    token.to_string()
}

#[cfg(test)]
mod tests {
    use super::sanitize_text;

    #[test]
    fn sanitizes_key_value_secret_tokens() {
        assert_eq!(
            sanitize_text("password=hunter2 token:abc host=dev"),
            "password=<redacted> token:<redacted> host=dev"
        );
    }

    #[test]
    fn leaves_normal_status_text_alone() {
        assert_eq!(
            sanitize_text("connected bastion with ssh pid 123"),
            "connected bastion with ssh pid 123"
        );
    }
}
