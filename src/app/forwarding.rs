use uuid::Uuid;

use crate::{
    app::{
        App, FocusArea, Modal,
        forwarding_form::{ForwardFormMode, ForwardFormState},
    },
    config::{
        model::{CumaSshConfig, ForwardRule, Profile},
        validation::validate_profile,
    },
    ssh::{ForwardRuntimeStatus, bind_endpoint, direction_label, rule_summary},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ForwardSelection {
    pub(super) profile_id: Uuid,
    pub(super) forward_index: usize,
}

impl ForwardSelection {
    fn new(profile_id: Uuid, forward_index: usize) -> Self {
        Self {
            profile_id,
            forward_index,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForwardListItem {
    profile_name: String,
    direction: String,
    bind: String,
    target: String,
    summary: String,
    status: String,
    message: Option<String>,
}

impl ForwardListItem {
    pub(super) fn new(
        profile: &Profile,
        forward: &ForwardRule,
        status: ForwardRuntimeStatus,
    ) -> Self {
        Self {
            profile_name: profile.name.clone(),
            direction: direction_label(forward).to_string(),
            bind: bind_endpoint(forward),
            target: crate::ssh::forwarding::target_endpoint(forward),
            summary: rule_summary(forward),
            status: status.label().to_string(),
            message: status.message().map(ToString::to_string),
        }
    }

    pub fn profile_name(&self) -> &str {
        &self.profile_name
    }

    pub fn direction(&self) -> &str {
        &self.direction
    }

    pub fn bind(&self) -> &str {
        &self.bind
    }

    pub fn target(&self) -> &str {
        &self.target
    }

    pub fn summary(&self) -> &str {
        &self.summary
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }
}

impl App {
    pub(super) fn open_forwarding_panel(&mut self) {
        self.focus = FocusArea::Forwarding;
        self.clamp_selected_forward();

        self.status_message = self
            .selected_profile()
            .map(|profile| {
                format!(
                    "showing {} forwarding rule(s) for {}",
                    profile.forwards.len(),
                    profile.name
                )
            })
            .unwrap_or_else(|| "no profile selected".to_string());
    }

    pub(super) fn open_create_forward_form(&mut self) {
        let Some(profile) = self.selected_profile() else {
            self.status_message = "no profile selected".to_string();
            return;
        };

        let profile_id = profile.id;
        let profile_name = profile.name.clone();

        self.forward_form = Some(ForwardFormState::create(profile_id));
        self.modal = Some(Modal::ForwardForm);
        self.focus = FocusArea::Forwarding;
        self.status_message = format!("adding forward for {profile_name}");
    }

    pub(super) fn open_edit_forward_form(&mut self) {
        let Some((rule_summary, form)) =
            self.selected_forward_rule()
                .map(|(profile, index, forward)| {
                    (
                        rule_summary(forward),
                        ForwardFormState::edit(profile.id, index, forward),
                    )
                })
        else {
            self.status_message = "no forwarding rule selected".to_string();
            return;
        };

        self.forward_form = Some(form);
        self.modal = Some(Modal::ForwardForm);
        self.focus = FocusArea::Forwarding;
        self.status_message = format!("editing forward {rule_summary}");
    }

    pub(super) fn ask_delete_selected_forward(&mut self) {
        let Some((profile, index, forward)) = self.selected_forward_rule() else {
            self.status_message = "no forwarding rule selected".to_string();
            return;
        };

        let profile_id = profile.id;
        let summary = rule_summary(forward);

        self.delete_forward_target = Some(ForwardSelection::new(profile_id, index));
        self.modal = Some(Modal::ConfirmDeleteForward);
        self.focus = FocusArea::Forwarding;
        self.status_message = format!("confirm delete forward {summary}");
    }

    pub(super) fn save_forward_form(&mut self) {
        let Some(form) = self.forward_form.clone() else {
            self.status_message = "no forwarding form is open".to_string();
            return;
        };

        let forward = match form.draft.to_rule() {
            Ok(forward) => forward,
            Err(messages) => {
                self.set_forward_form_messages(messages);
                self.status_message = "forward has validation errors".to_string();
                return;
            }
        };

        let profile_id = form.mode.profile_id();
        let mut config = self.config.clone();
        let Some(profile_index) = profile_index_by_id(&config, profile_id) else {
            self.set_forward_form_messages(vec!["profile no longer exists".to_string()]);
            self.status_message = "forward save failed".to_string();
            return;
        };

        let mut profile = config.profiles[profile_index].clone();
        let saved_index = match form.mode {
            ForwardFormMode::Create { .. } => {
                profile.forwards.push(forward);
                profile.forwards.len() - 1
            }
            ForwardFormMode::Edit { index, .. } => {
                let Some(existing) = profile.forwards.get_mut(index) else {
                    self.set_forward_form_messages(vec![
                        "forwarding rule no longer exists".to_string(),
                    ]);
                    self.status_message = "forward save failed".to_string();
                    return;
                };

                *existing = forward;
                index
            }
        };

        let report = validate_profile(&profile, &config, Some(profile.id));

        if report.has_errors() {
            let mut messages = report.errors().to_vec();
            messages.extend(report.warnings().iter().cloned());
            self.set_forward_form_messages(messages);
            self.status_message = "forward has validation errors".to_string();
            return;
        }

        let warnings = report.warnings().to_vec();
        let profile_name = profile.name.clone();
        config.profiles[profile_index] = profile;

        if let Err(error) = self.store.save(&config) {
            self.set_forward_form_messages(vec![format!("save failed: {error}")]);
            self.status_message = "forward save failed".to_string();
            return;
        }

        self.config = config;
        self.config_status = self.store.status_for(&self.config, false);
        self.forward_form = None;
        self.modal = None;
        self.selected_forward = Some(saved_index);
        self.refresh_visible_profiles();
        self.focus = FocusArea::Forwarding;

        let applied_note = if self.has_running_profile_session(profile_id) {
            "; reconnect session to apply changes"
        } else {
            ""
        };

        self.status_message = if let Some(warning) = warnings.first() {
            format!("saved forward for {profile_name} with warning: {warning}{applied_note}")
        } else {
            format!("saved forward for {profile_name}{applied_note}")
        };
    }

    pub(super) fn delete_selected_forward(&mut self) {
        let Some(target) = self.delete_forward_target else {
            self.status_message = "no forwarding rule selected".to_string();
            self.modal = None;
            return;
        };

        let mut config = self.config.clone();
        let Some(profile_index) = profile_index_by_id(&config, target.profile_id) else {
            self.status_message = "profile no longer exists".to_string();
            self.modal = None;
            self.delete_forward_target = None;
            return;
        };

        let Some(profile) = config.profiles.get_mut(profile_index) else {
            self.status_message = "profile no longer exists".to_string();
            self.modal = None;
            self.delete_forward_target = None;
            return;
        };

        if target.forward_index >= profile.forwards.len() {
            self.status_message = "forwarding rule no longer exists".to_string();
            self.modal = None;
            self.delete_forward_target = None;
            return;
        }

        let removed = profile.forwards.remove(target.forward_index);
        let profile_name = profile.name.clone();

        if let Err(error) = self.store.save(&config) {
            self.status_message = format!("delete failed: {error}");
            return;
        }

        self.config = config;
        self.config_status = self.store.status_for(&self.config, false);
        self.modal = None;
        self.delete_forward_target = None;
        self.selected_forward = Some(target.forward_index.saturating_sub(1));
        self.refresh_visible_profiles();
        self.clamp_selected_forward();
        self.focus = FocusArea::Forwarding;

        let applied_note = if self.has_running_profile_session(target.profile_id) {
            "; reconnect session to apply changes"
        } else {
            ""
        };

        self.status_message = format!(
            "deleted forward {} from {profile_name}{applied_note}",
            rule_summary(&removed)
        );
    }

    pub(super) fn move_selected_forward(&mut self, direction: isize) {
        let count = self
            .selected_profile()
            .map(|profile| profile.forwards.len())
            .unwrap_or_default();

        if count == 0 {
            self.selected_forward = None;
            self.status_message = "no forwarding rules for selected profile".to_string();
            return;
        }

        let next = match self.selected_forward {
            None => 0,
            Some(current) if direction.is_negative() => current.saturating_sub(1),
            Some(current) => current.saturating_add(1).min(count - 1),
        };

        self.selected_forward = Some(next);
    }

    pub(super) fn clamp_selected_forward(&mut self) {
        let count = self
            .selected_profile()
            .map(|profile| profile.forwards.len())
            .unwrap_or_default();

        self.selected_forward = if count == 0 {
            None
        } else {
            Some(self.selected_forward.unwrap_or_default().min(count - 1))
        };
    }

    pub(super) fn set_forward_form_messages(&mut self, messages: Vec<String>) {
        if let Some(form) = self.forward_form.as_mut() {
            form.set_messages(messages);
        }
    }

    fn selected_forward_rule(&self) -> Option<(&Profile, usize, &ForwardRule)> {
        let profile = self.selected_profile()?;
        let index = self.selected_forward_index()?;
        let forward = profile.forwards.get(index)?;

        Some((profile, index, forward))
    }
}

fn profile_index_by_id(config: &CumaSshConfig, profile_id: Uuid) -> Option<usize> {
    config
        .profiles
        .iter()
        .position(|profile| profile.id == profile_id)
}
