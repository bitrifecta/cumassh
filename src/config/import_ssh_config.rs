use std::{fs, io, path::Path};

use crate::config::{model::Profile, ssh_config_parser::parse_ssh_config};

#[derive(Debug, Clone, PartialEq)]
pub struct ImportedProfile {
    profile: Profile,
    source_host: String,
    warnings: Vec<String>,
}

impl ImportedProfile {
    pub(super) fn new(profile: Profile, source_host: String, warnings: Vec<String>) -> Self {
        Self {
            profile,
            source_host,
            warnings,
        }
    }

    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    pub fn into_profile(self) -> Profile {
        self.profile
    }

    pub fn source_host(&self) -> &str {
        &self.source_host
    }

    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SshConfigImportPreview {
    imports: Vec<ImportedProfile>,
    skipped: Vec<String>,
}

impl SshConfigImportPreview {
    pub(super) fn push_import(&mut self, import: ImportedProfile) {
        self.imports.push(import);
    }

    pub(super) fn push_skip(&mut self, message: impl Into<String>) {
        self.skipped.push(message.into());
    }

    pub fn imports(&self) -> &[ImportedProfile] {
        &self.imports
    }

    pub fn skipped(&self) -> &[String] {
        &self.skipped
    }

    pub fn import_count(&self) -> usize {
        self.imports.len()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SshConfigImportError {
    #[error("could not read SSH config {path}: {source}")]
    Read { path: String, source: io::Error },
}

pub fn preview_default_ssh_config() -> Result<SshConfigImportPreview, SshConfigImportError> {
    let path = default_ssh_config_path();
    preview_ssh_config_file(&path)
}

pub fn default_ssh_config_path() -> std::path::PathBuf {
    std::env::var_os("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join(".ssh")
        .join("config")
}

pub fn preview_ssh_config_file(
    path: &Path,
) -> Result<SshConfigImportPreview, SshConfigImportError> {
    let contents = fs::read_to_string(path).map_err(|source| SshConfigImportError::Read {
        path: path.display().to_string(),
        source,
    })?;

    Ok(preview_ssh_config(&contents))
}

pub fn preview_ssh_config(contents: &str) -> SshConfigImportPreview {
    parse_ssh_config(contents)
}
