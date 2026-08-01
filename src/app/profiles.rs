use std::path::PathBuf;

use crate::{
    app::{
        App, Modal,
        profile_form::{ProfileFormMode, ProfileFormState, optional_string},
    },
    config::{
        model::{CumaSshConfig, Profile},
        validation::validate_profile,
    },
};

impl App {
    pub(super) fn open_search(&mut self) {
        self.modal = Some(Modal::Search);
        self.status_message = "search profiles".to_string();
    }

    pub(super) fn open_create_profile_form(&mut self) {
        self.form = Some(ProfileFormState::create());
        self.modal = Some(Modal::ProfileForm);
        self.status_message = "creating profile".to_string();
    }

    pub(super) fn open_edit_profile_form(&mut self) {
        let Some(profile) = self.selected_profile().cloned() else {
            self.status_message = "no profile selected".to_string();
            return;
        };

        let group_name = self
            .config
            .group_name(profile.group_id)
            .unwrap_or_default()
            .to_string();

        self.form = Some(ProfileFormState::edit(&profile, group_name));
        self.modal = Some(Modal::ProfileForm);
        self.status_message = format!("editing profile {}", profile.name);
    }

    pub(super) fn ask_delete_selected_profile(&mut self) {
        let Some(profile) = self.selected_profile() else {
            self.status_message = "no profile selected".to_string();
            return;
        };

        let profile_id = profile.id;
        let profile_name = profile.name.clone();

        self.delete_target = Some(profile_id);
        self.modal = Some(Modal::ConfirmDelete);
        self.status_message = format!("confirm delete {profile_name}");
    }

    pub(super) fn clear_search(&mut self) {
        self.search_query.clear();
        self.refresh_visible_profiles();
        self.status_message = "search cleared".to_string();
    }

    pub(super) fn move_selected_profile(&mut self, direction: isize) {
        if self.visible_profiles.is_empty() {
            self.selected_profile = None;
            self.status_message = if self.config.profiles.is_empty() {
                "no profiles available".to_string()
            } else {
                "no profiles match search".to_string()
            };
            return;
        }

        let next = match self.selected_profile {
            None => 0,
            Some(current) if direction.is_negative() => current.saturating_sub(1),
            Some(current) => current
                .saturating_add(1)
                .min(self.visible_profiles.len() - 1),
        };

        self.selected_profile = Some(next);
        self.clamp_selected_forward();
    }

    pub(super) fn refresh_visible_profiles(&mut self) {
        let selected_id = self.selected_profile().map(|profile| profile.id);
        let query = self.search_query.trim().to_string();

        self.visible_profiles = self
            .config
            .profiles
            .iter()
            .enumerate()
            .filter_map(|(index, profile)| {
                let group_name = self.config.group_name(profile.group_id);

                if profile.matches_query(group_name, &query) {
                    Some(index)
                } else {
                    None
                }
            })
            .collect();

        self.selected_profile = selected_id
            .and_then(|id| {
                self.visible_profiles
                    .iter()
                    .position(|profile_index| self.config.profiles[*profile_index].id == id)
            })
            .or_else(|| (!self.visible_profiles.is_empty()).then_some(0));
        self.clamp_selected_forward();
    }

    pub(super) fn search_status_message(&self) -> String {
        if self.search_query.trim().is_empty() {
            "showing all profiles".to_string()
        } else {
            format!(
                "search '{}' matched {}/{} profiles",
                self.search_query,
                self.visible_profile_count(),
                self.total_profile_count()
            )
        }
    }

    pub(super) fn save_profile_form(&mut self) {
        let Some(form) = self.form.clone() else {
            self.status_message = "no profile form is open".to_string();
            return;
        };

        let (next_config, warnings, profile_name) = match self.config_from_form(&form) {
            Ok(result) => result,
            Err(messages) => {
                self.set_form_messages(messages);
                self.status_message = "profile has validation errors".to_string();
                return;
            }
        };

        if let Err(error) = self.store.save(&next_config) {
            self.set_form_messages(vec![format!("save failed: {error}")]);
            self.status_message = "profile save failed".to_string();
            return;
        }

        self.config = next_config;
        self.config_status = self.store.status_for(&self.config, false);
        self.form = None;
        self.modal = None;
        self.refresh_visible_profiles();

        self.status_message = if let Some(warning) = warnings.first() {
            format!("saved {profile_name} with warning: {warning}")
        } else {
            format!("saved profile {profile_name}")
        };
        self.record_diagnostic("config", self.status_message.clone());
    }

    fn config_from_form(
        &self,
        form: &ProfileFormState,
    ) -> Result<(CumaSshConfig, Vec<String>, String), Vec<String>> {
        let mut messages = Vec::new();
        let port = match form.draft.parse_port() {
            Ok(port) => port,
            Err(message) => {
                messages.push(message);
                0
            }
        };

        let name = form.draft.name.trim().to_string();
        let host = form.draft.host.trim().to_string();

        if !messages.is_empty() {
            return Err(messages);
        }

        let mut config = self.config.clone();
        let group_id = config.ensure_group(&form.draft.group);
        let mut profile = match form.mode {
            ProfileFormMode::Create => Profile::new(name.clone(), host.clone()),
            ProfileFormMode::Edit(profile_id) => config
                .profiles
                .iter()
                .find(|profile| profile.id == profile_id)
                .cloned()
                .ok_or_else(|| vec!["profile no longer exists".to_string()])?,
        };

        profile.name = name;
        profile.host = host;
        profile.port = port;
        profile.username = optional_string(&form.draft.username);
        profile.identity_file = optional_string(&form.draft.identity_file).map(PathBuf::from);
        profile.group_id = group_id;
        profile.tags = form.draft.tags();
        profile.reconnect = match form.draft.reconnect_config() {
            Ok(reconnect) => reconnect,
            Err(message) => return Err(vec![message]),
        };

        let report = validate_profile(&profile, &config, Some(profile.id));

        if report.has_errors() {
            let mut messages = report.errors().to_vec();
            messages.extend(report.warnings().iter().cloned());
            return Err(messages);
        }

        let warnings = if report.has_warnings() {
            report.warnings().to_vec()
        } else {
            Vec::new()
        };
        let profile_name = profile.name.clone();

        match form.mode {
            ProfileFormMode::Create => config.profiles.push(profile),
            ProfileFormMode::Edit(profile_id) => {
                let Some(existing) = config
                    .profiles
                    .iter_mut()
                    .find(|profile| profile.id == profile_id)
                else {
                    return Err(vec!["profile no longer exists".to_string()]);
                };

                *existing = profile;
            }
        }

        config.prune_empty_groups();

        Ok((config, warnings, profile_name))
    }

    pub(super) fn delete_selected_profile(&mut self) {
        let Some(target_id) = self.delete_target else {
            self.status_message = "no profile selected".to_string();
            self.modal = None;
            return;
        };

        let profile_name = self
            .config
            .profiles
            .iter()
            .find(|profile| profile.id == target_id)
            .map(|profile| profile.name.clone())
            .unwrap_or_else(|| "profile".to_string());

        let mut next_config = self.config.clone();
        let before = next_config.profiles.len();
        next_config
            .profiles
            .retain(|profile| profile.id != target_id);
        next_config.prune_empty_groups();

        if before == next_config.profiles.len() {
            self.status_message = "profile no longer exists".to_string();
            self.modal = None;
            self.delete_target = None;
            return;
        }

        if let Err(error) = self.store.save(&next_config) {
            self.status_message = format!("delete failed: {error}");
            return;
        }

        self.config = next_config;
        self.config_status = self.store.status_for(&self.config, false);
        self.modal = None;
        self.delete_target = None;
        self.refresh_visible_profiles();
        self.status_message = format!("deleted profile {profile_name}");
        self.record_diagnostic("config", self.status_message.clone());
    }

    pub(super) fn set_form_messages(&mut self, messages: Vec<String>) {
        if let Some(form) = self.form.as_mut() {
            form.set_messages(messages);
        }
    }
}
