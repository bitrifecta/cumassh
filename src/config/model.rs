use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const CONFIG_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CumaSshConfig {
    #[serde(default = "default_config_version")]
    pub version: u32,
    #[serde(default)]
    pub groups: Vec<Group>,
    #[serde(default)]
    pub profiles: Vec<Profile>,
}

impl CumaSshConfig {
    pub fn new() -> Self {
        Self {
            version: CONFIG_VERSION,
            groups: Vec::new(),
            profiles: Vec::new(),
        }
    }

    pub fn group_name(&self, group_id: Option<Uuid>) -> Option<&str> {
        let group_id = group_id?;

        self.groups
            .iter()
            .find(|group| group.id == group_id)
            .map(|group| group.name.as_str())
    }

    pub fn ensure_group(&mut self, name: &str) -> Option<Uuid> {
        let name = name.trim();

        if name.is_empty() {
            return None;
        }

        if let Some(group) = self
            .groups
            .iter()
            .find(|group| group.name.eq_ignore_ascii_case(name))
        {
            return Some(group.id);
        }

        let group = Group::new(name.to_string());
        let id = group.id;
        self.groups.push(group);
        Some(id)
    }

    pub fn prune_empty_groups(&mut self) {
        self.groups.retain(|group| {
            self.profiles
                .iter()
                .any(|profile| profile.group_id == Some(group.id))
        });
    }

    pub fn upgrade_legacy_defaults(&mut self) {
        for profile in &mut self.profiles {
            if profile.reconnect.initial_delay_ms == LEGACY_INITIAL_DELAY_MS
                && profile.reconnect.max_delay_ms == LEGACY_MAX_DELAY_MS
            {
                profile.reconnect.initial_delay_ms = default_initial_delay_ms();
                profile.reconnect.max_delay_ms = default_max_delay_ms();
            }
        }
    }
}

impl Default for CumaSshConfig {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Group {
    #[serde(default = "Uuid::new_v4")]
    pub id: Uuid,
    pub name: String,
    #[serde(default)]
    pub parent_id: Option<Uuid>,
}

impl Group {
    pub fn new(name: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            parent_id: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    #[serde(default = "Uuid::new_v4")]
    pub id: Uuid,
    pub name: String,
    pub host: String,
    #[serde(default = "default_ssh_port")]
    pub port: u16,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub identity_file: Option<PathBuf>,
    #[serde(default)]
    pub group_id: Option<Uuid>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub reconnect: ReconnectConfig,
    #[serde(default)]
    pub forwards: Vec<ForwardRule>,
    #[serde(default)]
    pub ssh_options: Vec<SshOption>,
}

impl Profile {
    pub fn new(name: String, host: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            host,
            port: default_ssh_port(),
            username: None,
            identity_file: None,
            group_id: None,
            tags: Vec::new(),
            reconnect: ReconnectConfig::default(),
            forwards: Vec::new(),
            ssh_options: Vec::new(),
        }
    }

    pub fn target_label(&self) -> String {
        let user_prefix = self
            .username
            .as_deref()
            .filter(|username| !username.trim().is_empty())
            .map(|username| format!("{username}@"))
            .unwrap_or_default();

        format!("{user_prefix}{}:{}", self.host, self.port)
    }

    pub fn matches_query(&self, group_name: Option<&str>, query: &str) -> bool {
        let query = query.trim().to_lowercase();

        if query.is_empty() {
            return true;
        }

        self.name.to_lowercase().contains(&query)
            || self.host.to_lowercase().contains(&query)
            || self
                .username
                .as_deref()
                .is_some_and(|username| username.to_lowercase().contains(&query))
            || group_name.is_some_and(|group| group.to_lowercase().contains(&query))
            || self
                .tags
                .iter()
                .any(|tag| tag.to_lowercase().contains(&query))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReconnectConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub max_attempts: Option<u32>,
    #[serde(default = "default_initial_delay_ms")]
    pub initial_delay_ms: u64,
    #[serde(default = "default_max_delay_ms")]
    pub max_delay_ms: u64,
    #[serde(default = "default_backoff_multiplier")]
    pub backoff_multiplier: f32,
}

impl Default for ReconnectConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            max_attempts: Some(10),
            initial_delay_ms: default_initial_delay_ms(),
            max_delay_ms: default_max_delay_ms(),
            backoff_multiplier: default_backoff_multiplier(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ForwardRule {
    Local {
        bind_host: Option<String>,
        bind_port: u16,
        target_host: String,
        target_port: u16,
    },
    Remote {
        bind_host: Option<String>,
        bind_port: u16,
        target_host: String,
        target_port: u16,
    },
    Dynamic {
        bind_host: Option<String>,
        bind_port: u16,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SshOption {
    pub key: String,
    #[serde(default)]
    pub value: Option<String>,
}

fn default_config_version() -> u32 {
    CONFIG_VERSION
}

fn default_ssh_port() -> u16 {
    22
}

const LEGACY_INITIAL_DELAY_MS: u64 = 1_000;
const LEGACY_MAX_DELAY_MS: u64 = 30_000;

fn default_initial_delay_ms() -> u64 {
    5_000
}

fn default_max_delay_ms() -> u64 {
    120_000
}

fn default_backoff_multiplier() -> f32 {
    2.0
}

#[cfg(test)]
mod tests {
    use super::{CumaSshConfig, Profile};

    #[test]
    fn profile_target_includes_user_when_present() {
        let mut profile = Profile::new("dev".to_string(), "dev.example.com".to_string());
        assert_eq!(profile.target_label(), "dev.example.com:22");

        profile.username = Some("alice".to_string());
        assert_eq!(profile.target_label(), "alice@dev.example.com:22");
    }

    #[test]
    fn ensure_group_reuses_case_insensitive_names() {
        let mut config = CumaSshConfig::default();

        let first = config.ensure_group("Production");
        let second = config.ensure_group("production");

        assert_eq!(first, second);
        assert_eq!(config.groups.len(), 1);
    }
}
