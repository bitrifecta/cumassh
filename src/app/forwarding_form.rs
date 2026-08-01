use uuid::Uuid;

use crate::config::model::ForwardRule;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ForwardFormMode {
    Create { profile_id: Uuid },
    Edit { profile_id: Uuid, index: usize },
}

impl ForwardFormMode {
    pub(super) fn profile_id(self) -> Uuid {
        match self {
            Self::Create { profile_id } | Self::Edit { profile_id, .. } => profile_id,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Create { .. } => "Add Forward",
            Self::Edit { .. } => "Edit Forward",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ForwardDirection {
    Local,
    Remote,
    Dynamic,
}

impl ForwardDirection {
    fn from_rule(forward: &ForwardRule) -> Self {
        match forward {
            ForwardRule::Local { .. } => Self::Local,
            ForwardRule::Remote { .. } => Self::Remote,
            ForwardRule::Dynamic { .. } => Self::Dynamic,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Remote => "remote",
            Self::Dynamic => "dynamic",
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Local => Self::Remote,
            Self::Remote => Self::Dynamic,
            Self::Dynamic => Self::Local,
        }
    }

    fn set_from_character(&mut self, character: char) -> bool {
        match character {
            'l' | 'L' => {
                *self = Self::Local;
                true
            }
            'r' | 'R' => {
                *self = Self::Remote;
                true
            }
            'd' | 'D' => {
                *self = Self::Dynamic;
                true
            }
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForwardFormField {
    Direction,
    BindHost,
    BindPort,
    TargetHost,
    TargetPort,
}

impl ForwardFormField {
    pub fn label(self) -> &'static str {
        match self {
            Self::Direction => "Direction",
            Self::BindHost => "Bind Host",
            Self::BindPort => "Bind Port",
            Self::TargetHost => "Target Host",
            Self::TargetPort => "Target Port",
        }
    }

    pub fn is_toggle(self) -> bool {
        self == Self::Direction
    }
}

const FORWARD_FORM_FIELDS: [ForwardFormField; 5] = [
    ForwardFormField::Direction,
    ForwardFormField::BindHost,
    ForwardFormField::BindPort,
    ForwardFormField::TargetHost,
    ForwardFormField::TargetPort,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ForwardDraft {
    pub(super) direction: ForwardDirection,
    bind_host: String,
    pub(super) bind_port: String,
    target_host: String,
    target_port: String,
}

impl ForwardDraft {
    pub(super) fn blank() -> Self {
        Self {
            direction: ForwardDirection::Local,
            bind_host: "127.0.0.1".to_string(),
            bind_port: String::new(),
            target_host: String::new(),
            target_port: String::new(),
        }
    }

    fn from_rule(forward: &ForwardRule) -> Self {
        match forward {
            ForwardRule::Local {
                bind_host,
                bind_port,
                target_host,
                target_port,
            }
            | ForwardRule::Remote {
                bind_host,
                bind_port,
                target_host,
                target_port,
            } => Self {
                direction: ForwardDirection::from_rule(forward),
                bind_host: bind_host.clone().unwrap_or_default(),
                bind_port: bind_port.to_string(),
                target_host: target_host.clone(),
                target_port: target_port.to_string(),
            },
            ForwardRule::Dynamic {
                bind_host,
                bind_port,
            } => Self {
                direction: ForwardDirection::Dynamic,
                bind_host: bind_host.clone().unwrap_or_default(),
                bind_port: bind_port.to_string(),
                target_host: String::new(),
                target_port: String::new(),
            },
        }
    }

    pub(super) fn to_rule(&self) -> Result<ForwardRule, Vec<String>> {
        let mut messages = Vec::new();
        let bind_host = optional_field(&self.bind_host);
        let bind_port = match parse_port_field(&self.bind_port, "bind port") {
            Ok(port) => port,
            Err(message) => {
                messages.push(message);
                0
            }
        };

        let target_host = self.target_host.trim().to_string();
        let target_port = if self.direction == ForwardDirection::Dynamic {
            0
        } else {
            match parse_port_field(&self.target_port, "target port") {
                Ok(port) => port,
                Err(message) => {
                    messages.push(message);
                    0
                }
            }
        };

        if self.direction != ForwardDirection::Dynamic && target_host.is_empty() {
            messages.push("target host is required".to_string());
        }

        if !messages.is_empty() {
            return Err(messages);
        }

        let rule = match self.direction {
            ForwardDirection::Local => ForwardRule::Local {
                bind_host,
                bind_port,
                target_host,
                target_port,
            },
            ForwardDirection::Remote => ForwardRule::Remote {
                bind_host,
                bind_port,
                target_host,
                target_port,
            },
            ForwardDirection::Dynamic => ForwardRule::Dynamic {
                bind_host,
                bind_port,
            },
        };

        Ok(rule)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForwardFormState {
    pub(super) mode: ForwardFormMode,
    pub(super) draft: ForwardDraft,
    active_field: usize,
    messages: Vec<String>,
}

impl ForwardFormState {
    pub(super) fn create(profile_id: Uuid) -> Self {
        Self {
            mode: ForwardFormMode::Create { profile_id },
            draft: ForwardDraft::blank(),
            active_field: 0,
            messages: Vec::new(),
        }
    }

    pub(super) fn edit(profile_id: Uuid, index: usize, forward: &ForwardRule) -> Self {
        Self {
            mode: ForwardFormMode::Edit { profile_id, index },
            draft: ForwardDraft::from_rule(forward),
            active_field: 0,
            messages: Vec::new(),
        }
    }

    pub fn mode_label(&self) -> &'static str {
        self.mode.label()
    }

    pub fn fields(&self) -> &'static [ForwardFormField] {
        &FORWARD_FORM_FIELDS
    }

    pub fn active_field(&self) -> ForwardFormField {
        FORWARD_FORM_FIELDS[self.active_field]
    }

    pub fn messages(&self) -> &[String] {
        &self.messages
    }

    pub fn field_value(&self, field: ForwardFormField) -> String {
        match field {
            ForwardFormField::Direction => self.draft.direction.label().to_string(),
            ForwardFormField::BindHost => self.draft.bind_host.clone(),
            ForwardFormField::BindPort => self.draft.bind_port.clone(),
            ForwardFormField::TargetHost => {
                if self.draft.direction == ForwardDirection::Dynamic {
                    "SOCKS proxy".to_string()
                } else {
                    self.draft.target_host.clone()
                }
            }
            ForwardFormField::TargetPort => {
                if self.draft.direction == ForwardDirection::Dynamic {
                    "n/a".to_string()
                } else {
                    self.draft.target_port.clone()
                }
            }
        }
    }

    pub(super) fn push_character(&mut self, character: char) {
        if character.is_control() {
            return;
        }

        if self.active_field() == ForwardFormField::Direction {
            if self.draft.direction.set_from_character(character) {
                self.messages.clear();
            }
            return;
        }

        if matches!(
            self.active_field(),
            ForwardFormField::BindPort | ForwardFormField::TargetPort
        ) && !character.is_ascii_digit()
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
            .min(FORWARD_FORM_FIELDS.len() - 1);
    }

    pub(super) fn previous_field(&mut self) {
        self.active_field = self.active_field.saturating_sub(1);
    }

    pub(super) fn toggle_current_field(&mut self) {
        if self.active_field() == ForwardFormField::Direction {
            self.draft.direction = self.draft.direction.next();
            self.messages.clear();
        }
    }

    pub(super) fn set_messages(&mut self, messages: Vec<String>) {
        self.messages = messages;
    }

    fn active_text_value_mut(&mut self) -> Option<&mut String> {
        match self.active_field() {
            ForwardFormField::Direction => None,
            ForwardFormField::BindHost => Some(&mut self.draft.bind_host),
            ForwardFormField::BindPort => Some(&mut self.draft.bind_port),
            ForwardFormField::TargetHost if self.draft.direction != ForwardDirection::Dynamic => {
                Some(&mut self.draft.target_host)
            }
            ForwardFormField::TargetPort if self.draft.direction != ForwardDirection::Dynamic => {
                Some(&mut self.draft.target_port)
            }
            ForwardFormField::TargetHost | ForwardFormField::TargetPort => None,
        }
    }
}

fn optional_field(value: &str) -> Option<String> {
    let trimmed = value.trim();

    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn parse_port_field(value: &str, label: &str) -> Result<u16, String> {
    let trimmed = value.trim();

    if trimmed.is_empty() {
        return Err(format!("{label} is required"));
    }

    let port = trimmed
        .parse::<u16>()
        .map_err(|_| format!("{label} must be between 1 and 65535"))?;

    if port == 0 {
        return Err(format!("{label} must be between 1 and 65535"));
    }

    Ok(port)
}
