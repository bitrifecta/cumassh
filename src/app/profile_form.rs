use uuid::Uuid;

use crate::config::model::{Profile, ReconnectConfig};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileFormMode {
    Create,
    Edit(Uuid),
}

impl ProfileFormMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Create => "Create Profile",
            Self::Edit(_) => "Edit Profile",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileFormField {
    Name,
    Host,
    Port,
    Username,
    IdentityFile,
    Group,
    Tags,
    ReconnectEnabled,
    ReconnectMaxAttempts,
    ReconnectInitialDelayMs,
    ReconnectMaxDelayMs,
    ReconnectBackoffMultiplier,
}

impl ProfileFormField {
    pub fn label(self) -> &'static str {
        match self {
            Self::Name => "Name",
            Self::Host => "Host",
            Self::Port => "Port",
            Self::Username => "Username",
            Self::IdentityFile => "Identity File",
            Self::Group => "Group",
            Self::Tags => "Tags",
            Self::ReconnectEnabled => "Auto Reconnect",
            Self::ReconnectMaxAttempts => "Max Attempts",
            Self::ReconnectInitialDelayMs => "Initial Delay",
            Self::ReconnectMaxDelayMs => "Max Delay",
            Self::ReconnectBackoffMultiplier => "Backoff",
        }
    }

    pub fn is_toggle(self) -> bool {
        matches!(self, Self::ReconnectEnabled)
    }
}

const PROFILE_FORM_FIELDS: [ProfileFormField; 12] = [
    ProfileFormField::Name,
    ProfileFormField::Host,
    ProfileFormField::Port,
    ProfileFormField::Username,
    ProfileFormField::IdentityFile,
    ProfileFormField::Group,
    ProfileFormField::Tags,
    ProfileFormField::ReconnectEnabled,
    ProfileFormField::ReconnectMaxAttempts,
    ProfileFormField::ReconnectInitialDelayMs,
    ProfileFormField::ReconnectMaxDelayMs,
    ProfileFormField::ReconnectBackoffMultiplier,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileDraft {
    pub(super) name: String,
    pub(super) host: String,
    pub(super) port: String,
    pub(super) username: String,
    pub(super) identity_file: String,
    pub(super) group: String,
    pub(super) tags: String,
    reconnect_enabled: bool,
    reconnect_max_attempts: String,
    reconnect_initial_delay_ms: String,
    reconnect_max_delay_ms: String,
    reconnect_backoff_multiplier: String,
}

impl ProfileDraft {
    fn blank() -> Self {
        Self {
            name: String::new(),
            host: String::new(),
            port: "22".to_string(),
            username: String::new(),
            identity_file: String::new(),
            group: String::new(),
            tags: String::new(),
            reconnect_enabled: false,
            reconnect_max_attempts: "10".to_string(),
            reconnect_initial_delay_ms: "5000".to_string(),
            reconnect_max_delay_ms: "120000".to_string(),
            reconnect_backoff_multiplier: "2.0".to_string(),
        }
    }

    fn from_profile(profile: &Profile, group_name: String) -> Self {
        Self {
            name: profile.name.clone(),
            host: profile.host.clone(),
            port: profile.port.to_string(),
            username: profile.username.clone().unwrap_or_default(),
            identity_file: profile
                .identity_file
                .as_ref()
                .map(|path| path.display().to_string())
                .unwrap_or_default(),
            group: group_name,
            tags: profile.tags.join(", "),
            reconnect_enabled: profile.reconnect.enabled,
            reconnect_max_attempts: profile
                .reconnect
                .max_attempts
                .map(|attempts| attempts.to_string())
                .unwrap_or_default(),
            reconnect_initial_delay_ms: profile.reconnect.initial_delay_ms.to_string(),
            reconnect_max_delay_ms: profile.reconnect.max_delay_ms.to_string(),
            reconnect_backoff_multiplier: profile.reconnect.backoff_multiplier.to_string(),
        }
    }

    pub(super) fn parse_port(&self) -> Result<u16, String> {
        let port = self.port.trim();

        if port.is_empty() {
            return Err("port is required".to_string());
        }

        let port = port
            .parse::<u16>()
            .map_err(|_| "port must be between 1 and 65535".to_string())?;

        if port == 0 {
            return Err("port must be between 1 and 65535".to_string());
        }

        Ok(port)
    }

    pub(super) fn tags(&self) -> Vec<String> {
        let mut tags = Vec::new();

        for tag in self
            .tags
            .split(',')
            .map(str::trim)
            .filter(|tag| !tag.is_empty())
        {
            if !tags.iter().any(|existing| existing == tag) {
                tags.push(tag.to_string());
            }
        }

        tags
    }

    pub(super) fn reconnect_config(&self) -> Result<ReconnectConfig, String> {
        let max_attempts = optional_string(&self.reconnect_max_attempts)
            .map(|value| {
                value
                    .parse::<u32>()
                    .map_err(|_| "max attempts must be a positive integer or empty".to_string())
            })
            .transpose()?;

        let initial_delay_ms = parse_u64_field(&self.reconnect_initial_delay_ms, "initial delay")?;
        let max_delay_ms = parse_u64_field(&self.reconnect_max_delay_ms, "max delay")?;
        let backoff_multiplier = self
            .reconnect_backoff_multiplier
            .trim()
            .parse::<f32>()
            .map_err(|_| "backoff must be a number".to_string())?;

        Ok(ReconnectConfig {
            enabled: self.reconnect_enabled,
            max_attempts,
            initial_delay_ms,
            max_delay_ms,
            backoff_multiplier,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileFormState {
    pub(super) mode: ProfileFormMode,
    pub(super) draft: ProfileDraft,
    active_field: usize,
    messages: Vec<String>,
}

impl ProfileFormState {
    pub(super) fn create() -> Self {
        Self {
            mode: ProfileFormMode::Create,
            draft: ProfileDraft::blank(),
            active_field: 0,
            messages: Vec::new(),
        }
    }

    pub(super) fn edit(profile: &Profile, group_name: String) -> Self {
        Self {
            mode: ProfileFormMode::Edit(profile.id),
            draft: ProfileDraft::from_profile(profile, group_name),
            active_field: 0,
            messages: Vec::new(),
        }
    }

    pub fn mode_label(&self) -> &'static str {
        self.mode.label()
    }

    pub fn fields(&self) -> &'static [ProfileFormField] {
        &PROFILE_FORM_FIELDS
    }

    pub fn active_field(&self) -> ProfileFormField {
        PROFILE_FORM_FIELDS[self.active_field]
    }

    pub fn messages(&self) -> &[String] {
        &self.messages
    }

    pub fn field_value(&self, field: ProfileFormField) -> String {
        match field {
            ProfileFormField::Name => self.draft.name.clone(),
            ProfileFormField::Host => self.draft.host.clone(),
            ProfileFormField::Port => self.draft.port.clone(),
            ProfileFormField::Username => self.draft.username.clone(),
            ProfileFormField::IdentityFile => self.draft.identity_file.clone(),
            ProfileFormField::Group => self.draft.group.clone(),
            ProfileFormField::Tags => self.draft.tags.clone(),
            ProfileFormField::ReconnectEnabled => {
                if self.draft.reconnect_enabled {
                    "enabled".to_string()
                } else {
                    "disabled".to_string()
                }
            }
            ProfileFormField::ReconnectMaxAttempts => self.draft.reconnect_max_attempts.clone(),
            ProfileFormField::ReconnectInitialDelayMs => {
                self.draft.reconnect_initial_delay_ms.clone()
            }
            ProfileFormField::ReconnectMaxDelayMs => self.draft.reconnect_max_delay_ms.clone(),
            ProfileFormField::ReconnectBackoffMultiplier => {
                self.draft.reconnect_backoff_multiplier.clone()
            }
        }
    }

    pub(super) fn push_character(&mut self, character: char) {
        if character.is_control() {
            return;
        }

        if self.active_field().is_toggle() {
            if matches!(character, 'y' | 'Y' | 't' | 'T') {
                self.draft.reconnect_enabled = true;
            } else if matches!(character, 'n' | 'N' | 'f' | 'F') {
                self.draft.reconnect_enabled = false;
            }

            return;
        }

        if matches!(
            self.active_field(),
            ProfileFormField::Port
                | ProfileFormField::ReconnectMaxAttempts
                | ProfileFormField::ReconnectInitialDelayMs
                | ProfileFormField::ReconnectMaxDelayMs
        ) && !character.is_ascii_digit()
        {
            return;
        }

        if self.active_field() == ProfileFormField::ReconnectBackoffMultiplier
            && !character.is_ascii_digit()
            && character != '.'
        {
            return;
        }

        if let Some(value) = self.active_text_value_mut() {
            value.push(character);
        }

        self.messages.clear();
    }

    pub(super) fn backspace(&mut self) {
        if let Some(value) = self.active_text_value_mut() {
            value.pop();
        }

        self.messages.clear();
    }

    pub(super) fn next_field(&mut self) {
        self.active_field = self
            .active_field
            .saturating_add(1)
            .min(PROFILE_FORM_FIELDS.len() - 1);
    }

    pub(super) fn previous_field(&mut self) {
        self.active_field = self.active_field.saturating_sub(1);
    }

    pub(super) fn toggle_current_field(&mut self) {
        if self.active_field() == ProfileFormField::ReconnectEnabled {
            self.draft.reconnect_enabled = !self.draft.reconnect_enabled;
            self.messages.clear();
        }
    }

    pub(super) fn set_messages(&mut self, messages: Vec<String>) {
        self.messages = messages;
    }

    fn active_text_value_mut(&mut self) -> Option<&mut String> {
        match self.active_field() {
            ProfileFormField::Name => Some(&mut self.draft.name),
            ProfileFormField::Host => Some(&mut self.draft.host),
            ProfileFormField::Port => Some(&mut self.draft.port),
            ProfileFormField::Username => Some(&mut self.draft.username),
            ProfileFormField::IdentityFile => Some(&mut self.draft.identity_file),
            ProfileFormField::Group => Some(&mut self.draft.group),
            ProfileFormField::Tags => Some(&mut self.draft.tags),
            ProfileFormField::ReconnectEnabled => None,
            ProfileFormField::ReconnectMaxAttempts => Some(&mut self.draft.reconnect_max_attempts),
            ProfileFormField::ReconnectInitialDelayMs => {
                Some(&mut self.draft.reconnect_initial_delay_ms)
            }
            ProfileFormField::ReconnectMaxDelayMs => Some(&mut self.draft.reconnect_max_delay_ms),
            ProfileFormField::ReconnectBackoffMultiplier => {
                Some(&mut self.draft.reconnect_backoff_multiplier)
            }
        }
    }
}

pub(super) fn optional_string(value: &str) -> Option<String> {
    let trimmed = value.trim();

    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn parse_u64_field(value: &str, label: &str) -> Result<u64, String> {
    value
        .trim()
        .parse::<u64>()
        .map_err(|_| format!("{label} must be a positive integer"))
}
