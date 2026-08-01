use std::{collections::HashSet, fmt, path::Path};

use uuid::Uuid;

use super::model::{CumaSshConfig, ForwardRule, Profile};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ValidationReport {
    errors: Vec<String>,
    warnings: Vec<String>,
}

impl ValidationReport {
    pub fn push_error(&mut self, message: impl Into<String>) {
        self.errors.push(message.into());
    }

    pub fn push_warning(&mut self, message: impl Into<String>) {
        self.warnings.push(message.into());
    }

    pub fn errors(&self) -> &[String] {
        &self.errors
    }

    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }

    pub fn has_warnings(&self) -> bool {
        !self.warnings.is_empty()
    }

    pub fn first_message(&self) -> Option<&str> {
        self.errors
            .first()
            .or_else(|| self.warnings.first())
            .map(String::as_str)
    }

    pub fn merge(&mut self, mut other: ValidationReport) {
        self.errors.append(&mut other.errors);
        self.warnings.append(&mut other.warnings);
    }
}

impl fmt::Display for ValidationReport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = self
            .first_message()
            .unwrap_or("validation failed without a specific message");

        write!(formatter, "{message}")
    }
}

pub fn validate_config(config: &CumaSshConfig) -> ValidationReport {
    let mut report = ValidationReport::default();

    for profile in &config.profiles {
        report.merge(validate_profile(profile, config, Some(profile.id)));
    }

    report
}

pub fn validate_profile(
    profile: &Profile,
    config: &CumaSshConfig,
    current_profile_id: Option<Uuid>,
) -> ValidationReport {
    let mut report = ValidationReport::default();

    if profile.name.trim().is_empty() {
        report.push_error("profile name is required");
    }

    if profile.host.trim().is_empty() {
        report.push_error("host is required");
    }

    if profile.host.trim_start().starts_with('-') {
        report.push_error("host must not start with '-'");
    }

    if profile.port == 0 {
        report.push_error("port must be between 1 and 65535");
    }

    if let Some(identity_file) = &profile.identity_file {
        warn_if_identity_file_is_missing(identity_file, &mut report);
        warn_if_identity_file_permissions_are_loose(identity_file, &mut report);
    }

    if let Some(group_id) = profile.group_id
        && !config.groups.iter().any(|group| group.id == group_id)
    {
        report.push_warning(format!(
            "profile '{}' references a missing group",
            profile.name
        ));
    }

    validate_duplicate_names(profile, config, current_profile_id, &mut report);
    validate_reconnect_config(profile, &mut report);
    validate_raw_ssh_options(profile, &mut report);
    validate_forwards(profile, &mut report);

    report
}

fn validate_reconnect_config(profile: &Profile, report: &mut ValidationReport) {
    if profile.reconnect.max_attempts == Some(0) {
        report.push_error(format!(
            "profile '{}' reconnect max attempts must be greater than 0 or empty",
            profile.name
        ));
    }

    if profile.reconnect.initial_delay_ms == 0 {
        report.push_error(format!(
            "profile '{}' reconnect initial delay must be greater than 0",
            profile.name
        ));
    }

    if profile.reconnect.max_delay_ms == 0 {
        report.push_error(format!(
            "profile '{}' reconnect max delay must be greater than 0",
            profile.name
        ));
    }

    if profile.reconnect.max_delay_ms < profile.reconnect.initial_delay_ms {
        report.push_error(format!(
            "profile '{}' reconnect max delay must be greater than or equal to initial delay",
            profile.name
        ));
    }

    if !profile.reconnect.backoff_multiplier.is_finite()
        || profile.reconnect.backoff_multiplier < 1.0
    {
        report.push_error(format!(
            "profile '{}' reconnect backoff must be at least 1.0",
            profile.name
        ));
    }
}

fn validate_raw_ssh_options(profile: &Profile, report: &mut ValidationReport) {
    for option in &profile.ssh_options {
        if option.key.trim().is_empty() {
            report.push_error(format!(
                "profile '{}' has an empty SSH option key",
                profile.name
            ));
        }
    }
}

fn warn_if_identity_file_is_missing(identity_file: &Path, report: &mut ValidationReport) {
    if !identity_file.exists() {
        report.push_warning(format!(
            "identity file does not exist: {}",
            identity_file.display()
        ));
    }
}

fn warn_if_identity_file_permissions_are_loose(
    identity_file: &Path,
    report: &mut ValidationReport,
) {
    if let Some(warning) = crate::security::identity_file_permission_warning(identity_file) {
        report.push_warning(warning);
    }
}

fn validate_duplicate_names(
    profile: &Profile,
    config: &CumaSshConfig,
    current_profile_id: Option<Uuid>,
    report: &mut ValidationReport,
) {
    for existing in &config.profiles {
        if Some(existing.id) == current_profile_id {
            continue;
        }

        if !existing.name.eq_ignore_ascii_case(profile.name.trim()) {
            continue;
        }

        if existing.group_id == profile.group_id {
            report.push_error(format!(
                "profile name '{}' already exists in this group",
                profile.name
            ));
        } else {
            report.push_warning(format!(
                "profile name '{}' also exists in another group",
                profile.name
            ));
        }
    }
}

fn validate_forwards(profile: &Profile, report: &mut ValidationReport) {
    let mut local_binds = HashSet::new();

    for forward in &profile.forwards {
        match forward {
            ForwardRule::Local {
                bind_host,
                bind_port,
                target_host,
                target_port,
                ..
            } => {
                validate_bind_port(profile, *bind_port, report);
                warn_if_privileged_local_bind(profile, *bind_port, report);
                validate_local_bind_conflict(
                    profile,
                    bind_host,
                    *bind_port,
                    &mut local_binds,
                    report,
                );
                validate_forward_target(profile, target_host, *target_port, report);
            }
            ForwardRule::Remote {
                bind_port,
                target_host,
                target_port,
                ..
            } => {
                validate_bind_port(profile, *bind_port, report);
                validate_forward_target(profile, target_host, *target_port, report);
            }
            ForwardRule::Dynamic {
                bind_host,
                bind_port,
            } => {
                validate_bind_port(profile, *bind_port, report);
                warn_if_privileged_local_bind(profile, *bind_port, report);
                validate_local_bind_conflict(
                    profile,
                    bind_host,
                    *bind_port,
                    &mut local_binds,
                    report,
                );
            }
        }
    }
}

fn validate_bind_port(profile: &Profile, bind_port: u16, report: &mut ValidationReport) {
    if bind_port == 0 {
        report.push_error(format!(
            "profile '{}' has a forwarding bind port of 0",
            profile.name
        ));
    }
}

fn validate_forward_target(
    profile: &Profile,
    target_host: &str,
    target_port: u16,
    report: &mut ValidationReport,
) {
    if target_host.trim().is_empty() {
        report.push_error(format!(
            "profile '{}' has a forwarding target without a host",
            profile.name
        ));
    }

    if target_port == 0 {
        report.push_error(format!(
            "profile '{}' has a forwarding target port of 0",
            profile.name
        ));
    }
}

fn validate_local_bind_conflict(
    profile: &Profile,
    bind_host: &Option<String>,
    bind_port: u16,
    local_binds: &mut HashSet<(String, u16)>,
    report: &mut ValidationReport,
) {
    let bind_key = (
        bind_host
            .as_deref()
            .map(str::trim)
            .filter(|host| !host.is_empty())
            .unwrap_or("localhost")
            .to_ascii_lowercase(),
        bind_port,
    );

    if !local_binds.insert(bind_key) {
        report.push_error(format!(
            "profile '{}' has multiple local forwards using the same bind address and port",
            profile.name
        ));
    }
}

fn warn_if_privileged_local_bind(profile: &Profile, bind_port: u16, report: &mut ValidationReport) {
    if cfg!(unix) && (1..1024).contains(&bind_port) {
        report.push_warning(format!(
            "profile '{}' forwards a privileged local port and may require elevated permissions",
            profile.name
        ));
    }
}
