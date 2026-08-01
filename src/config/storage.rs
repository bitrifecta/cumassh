use std::{
    fs, io,
    path::{Path, PathBuf},
};

use directories::ProjectDirs;
use thiserror::Error;

use super::{
    model::{CONFIG_VERSION, CumaSshConfig},
    validation::{ValidationReport, validate_config},
};

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("could not access config file {path}: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error("could not parse config file {path}: {source}")]
    Parse {
        path: PathBuf,
        source: toml::de::Error,
    },
    #[error("could not encode config file {path}: {source}")]
    Encode {
        path: PathBuf,
        source: toml::ser::Error,
    },
    #[error("config file {path} is invalid: {report}")]
    Invalid {
        path: PathBuf,
        report: ValidationReport,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigStatus {
    path: PathBuf,
    profile_count: usize,
    loaded: bool,
    created: bool,
}

impl ConfigStatus {
    pub fn new(path: PathBuf, profile_count: usize, loaded: bool, created: bool) -> Self {
        Self {
            path,
            profile_count,
            loaded,
            created,
        }
    }

    pub fn not_loaded(path: PathBuf) -> Self {
        Self::new(path, 0, false, false)
    }

    pub fn path_label(&self) -> String {
        self.path.display().to_string()
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn profile_count(&self) -> usize {
        self.profile_count
    }

    pub fn load_state(&self) -> &'static str {
        match (self.loaded, self.created) {
            (true, true) => "created",
            (true, false) => "loaded",
            (false, _) => "pending",
        }
    }
}

#[derive(Debug, Clone)]
pub struct LoadOutcome {
    pub config: CumaSshConfig,
    pub status: ConfigStatus,
}

#[derive(Debug, Clone)]
pub struct ConfigStore {
    path: PathBuf,
}

impl ConfigStore {
    pub fn default_path() -> PathBuf {
        if let Some(project_dirs) = ProjectDirs::from("", "", "cumassh") {
            return project_dirs.config_dir().join("config.toml");
        }

        PathBuf::from("cumassh").join("config.toml")
    }

    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn default() -> Self {
        Self::new(Self::default_path())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load_or_create(&self) -> Result<LoadOutcome, ConfigError> {
        if self.path.exists() {
            let config = self.load()?;
            let status = self.status_for(&config, false);
            return Ok(LoadOutcome { config, status });
        }

        let config = CumaSshConfig::default();
        self.save(&config)?;
        let status = self.status_for(&config, true);

        Ok(LoadOutcome { config, status })
    }

    pub fn load(&self) -> Result<CumaSshConfig, ConfigError> {
        let contents = fs::read_to_string(&self.path).map_err(|source| ConfigError::Io {
            path: self.path.clone(),
            source,
        })?;

        let mut config =
            toml::from_str::<CumaSshConfig>(&contents).map_err(|source| ConfigError::Parse {
                path: self.path.clone(),
                source,
            })?;

        self.ensure_supported_version(&config)?;
        config.upgrade_legacy_defaults();
        let report = validate_config(&config);

        if report.has_errors() {
            return Err(ConfigError::Invalid {
                path: self.path.clone(),
                report,
            });
        }

        Ok(config)
    }

    pub fn save(&self, config: &CumaSshConfig) -> Result<(), ConfigError> {
        let report = validate_config(config);

        if report.has_errors() {
            return Err(ConfigError::Invalid {
                path: self.path.clone(),
                report,
            });
        }

        let encoded = toml::to_string_pretty(config).map_err(|source| ConfigError::Encode {
            path: self.path.clone(),
            source,
        })?;

        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|source| ConfigError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }

        let temp_path = self.temp_path();
        fs::write(&temp_path, encoded).map_err(|source| ConfigError::Io {
            path: temp_path.clone(),
            source,
        })?;

        crate::security::apply_config_file_permissions(&temp_path).map_err(|source| {
            ConfigError::Io {
                path: temp_path.clone(),
                source,
            }
        })?;

        fs::rename(&temp_path, &self.path).map_err(|source| ConfigError::Io {
            path: self.path.clone(),
            source,
        })?;

        Ok(())
    }

    pub fn status_for(&self, config: &CumaSshConfig, created: bool) -> ConfigStatus {
        ConfigStatus::new(self.path.clone(), config.profiles.len(), true, created)
    }

    fn ensure_supported_version(&self, config: &CumaSshConfig) -> Result<(), ConfigError> {
        if config.version == CONFIG_VERSION {
            return Ok(());
        }

        let mut report = ValidationReport::default();
        report.push_error(format!(
            "unsupported config version {}; expected {}",
            config.version, CONFIG_VERSION
        ));

        Err(ConfigError::Invalid {
            path: self.path.clone(),
            report,
        })
    }

    fn temp_path(&self) -> PathBuf {
        let file_name = self
            .path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("config.toml");

        self.path
            .with_file_name(format!(".{file_name}.{}.tmp", std::process::id()))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use uuid::Uuid;

    use super::ConfigStore;
    use crate::config::model::{CumaSshConfig, Profile};

    #[test]
    fn first_load_creates_config_file() {
        let path = test_config_path("first-load");
        let store = ConfigStore::new(path.clone());

        let outcome = store.load_or_create().expect("create config");

        assert!(path.exists());
        assert_eq!(outcome.config.version, 1);
        assert_eq!(outcome.status.profile_count(), 0);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn save_and_load_round_trips_profiles() {
        let path = test_config_path("round-trip");
        let store = ConfigStore::new(path.clone());
        let mut config = CumaSshConfig::default();
        let mut profile = Profile::new("dev".to_string(), "dev.example.com".to_string());
        profile.username = Some("alice".to_string());
        profile.tags = vec!["rust".to_string(), "staging".to_string()];
        config.profiles.push(profile.clone());

        store.save(&config).expect("save config");
        let loaded = store.load().expect("load config");

        assert_eq!(loaded.profiles, vec![profile]);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn load_upgrades_legacy_reconnect_defaults() {
        let path = test_config_path("legacy-reconnect");
        let store = ConfigStore::new(path.clone());
        fs::write(
            &path,
            r#"
version = 1

[[profiles]]
name = "legacy"
host = "legacy.example.com"

[profiles.reconnect]
enabled = true
max_attempts = 10
initial_delay_ms = 1000
max_delay_ms = 30000
backoff_multiplier = 2.0
"#,
        )
        .expect("write legacy config");

        let loaded = store.load().expect("load config");

        assert_eq!(loaded.profiles[0].reconnect.initial_delay_ms, 5_000);
        assert_eq!(loaded.profiles[0].reconnect.max_delay_ms, 120_000);
        let _ = fs::remove_file(path);
    }

    fn test_config_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("cumassh-{name}-{}.toml", Uuid::new_v4()))
    }
}
