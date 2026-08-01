use crate::{
    app::{
        App, FocusArea, Modal,
        commands::CommandPaletteState,
        forwarding_form::ForwardFormState,
        profile_form::ProfileFormState,
        sessions::{Session, SessionSummary},
    },
    config::{ConfigStatus, SshConfigImportPreview, model::Profile},
    logging::DiagnosticEvent,
    ssh::BackendStatus,
    terminal::Viewport,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileListItem {
    name: String,
    target: String,
    metadata: String,
}

impl ProfileListItem {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn target(&self) -> &str {
        &self.target
    }

    pub fn metadata(&self) -> &str {
        &self.metadata
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportPreviewItem {
    name: String,
    target: String,
    status: String,
    warnings: Vec<String>,
}

impl ImportPreviewItem {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn target(&self) -> &str {
        &self.target
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }
}

impl App {
    pub fn should_quit(&self) -> bool {
        self.should_quit
    }

    pub fn focus(&self) -> FocusArea {
        self.focus
    }

    pub fn modal(&self) -> Option<Modal> {
        self.modal
    }

    pub fn profile_items(&self) -> Vec<ProfileListItem> {
        self.visible_profiles
            .iter()
            .filter_map(|profile_index| self.config.profiles.get(*profile_index))
            .map(|profile| self.profile_list_item(profile))
            .collect()
    }

    pub fn selected_profile_index(&self) -> Option<usize> {
        self.selected_profile
    }

    pub fn selected_profile(&self) -> Option<&Profile> {
        self.selected_profile
            .and_then(|visible_index| self.visible_profiles.get(visible_index))
            .and_then(|profile_index| self.config.profiles.get(*profile_index))
    }

    pub fn selected_profile_group_name(&self) -> Option<&str> {
        self.selected_profile()
            .and_then(|profile| self.config.group_name(profile.group_id))
    }

    pub fn delete_target_profile(&self) -> Option<&Profile> {
        let target_id = self.delete_target?;

        self.config
            .profiles
            .iter()
            .find(|profile| profile.id == target_id)
    }

    pub fn session_summaries(&self) -> Vec<SessionSummary> {
        self.sessions
            .iter()
            .enumerate()
            .filter(|(_, session)| session.is_interactive())
            .map(|(index, session)| session.summary(Some(index) == self.active_session))
            .collect()
    }

    pub fn active_session(&self) -> Option<&Session> {
        self.active_session
            .and_then(|active_session| self.sessions.get(active_session))
            .filter(|session| session.is_interactive())
    }

    pub fn status_message(&self) -> &str {
        &self.status_message
    }

    pub fn tick_count(&self) -> u64 {
        self.tick_count
    }

    pub fn viewport(&self) -> Viewport {
        self.viewport
    }

    pub fn config_status(&self) -> &ConfigStatus {
        &self.config_status
    }

    pub fn backend_status(&self) -> &BackendStatus {
        &self.backend_status
    }

    pub fn search_query(&self) -> &str {
        &self.search_query
    }

    pub fn profile_form(&self) -> Option<&ProfileFormState> {
        self.form.as_ref()
    }

    pub fn forwarding_form(&self) -> Option<&ForwardFormState> {
        self.forward_form.as_ref()
    }

    pub fn command_palette(&self) -> Option<&CommandPaletteState> {
        self.command_palette.as_ref()
    }

    pub fn diagnostic_events(&self) -> Vec<DiagnosticEvent> {
        self.diagnostics.events().rev().cloned().collect()
    }

    pub fn diagnostics_started_at(&self) -> std::time::SystemTime {
        self.diagnostics.started_at()
    }

    pub fn import_preview_items(&self) -> Vec<ImportPreviewItem> {
        let Some(preview) = &self.import_preview else {
            return Vec::new();
        };

        preview
            .imports()
            .iter()
            .map(|import| {
                let profile = import.profile();
                let duplicate = self
                    .config
                    .profiles
                    .iter()
                    .any(|existing| existing.name.eq_ignore_ascii_case(profile.name.trim()));

                ImportPreviewItem {
                    name: import.source_host().to_string(),
                    target: profile.target_label(),
                    status: if duplicate {
                        "skip duplicate"
                    } else {
                        "import"
                    }
                    .to_string(),
                    warnings: import.warnings().to_vec(),
                }
            })
            .collect()
    }

    pub fn import_preview_skipped(&self) -> &[String] {
        self.import_preview
            .as_ref()
            .map(SshConfigImportPreview::skipped)
            .unwrap_or(&[])
    }

    pub fn import_preview_count(&self) -> usize {
        self.import_preview
            .as_ref()
            .map(SshConfigImportPreview::import_count)
            .unwrap_or_default()
    }

    pub fn config_permission_warning(&self) -> Option<String> {
        crate::security::config_file_permission_warning(self.config_status.path())
    }

    pub fn total_profile_count(&self) -> usize {
        debug_assert_eq!(
            self.config_status.profile_count(),
            self.config.profiles.len(),
            "config status profile count should mirror app config"
        );

        self.config.profiles.len()
    }

    pub fn visible_profile_count(&self) -> usize {
        self.visible_profiles.len()
    }

    pub fn active_session_count(&self) -> usize {
        self.interactive_session_count()
    }

    pub fn active_connection_count(&self) -> usize {
        self.sessions
            .iter()
            .filter(|session| session.state().is_active_or_pending())
            .count()
    }

    fn profile_list_item(&self, profile: &Profile) -> ProfileListItem {
        let mut metadata = Vec::new();

        if let Some(group_name) = self.config.group_name(profile.group_id) {
            metadata.push(group_name.to_string());
        }

        if !profile.tags.is_empty() {
            metadata.push(profile.tags.join(", "));
        }

        if profile.reconnect.enabled {
            metadata.push("reconnect".to_string());
        }

        if !profile.forwards.is_empty() {
            metadata.push(format!("{} forward(s)", profile.forwards.len()));
        }

        ProfileListItem {
            name: profile.name.clone(),
            target: profile.target_label(),
            metadata: metadata.join(" / "),
        }
    }
}
