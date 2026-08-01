use uuid::Uuid;

use crate::{
    app::{App, forwarding::ForwardListItem},
    config::model::Profile,
    ssh::{ForwardRuntimeState, ForwardRuntimeStatus},
};

impl App {
    pub fn forwarding_items(&self) -> Vec<ForwardListItem> {
        let Some(profile) = self.selected_profile() else {
            return Vec::new();
        };

        profile
            .forwards
            .iter()
            .enumerate()
            .map(|(index, forward)| {
                let status = self.forward_runtime_status(profile.id, index);
                ForwardListItem::new(profile, forward, status)
            })
            .collect()
    }

    pub fn selected_forward_index(&self) -> Option<usize> {
        let count = self
            .selected_profile()
            .map(|profile| profile.forwards.len())
            .unwrap_or_default();

        if count == 0 {
            None
        } else {
            self.selected_forward.map(|index| index.min(count - 1))
        }
    }

    pub fn delete_target_forward(&self) -> Option<ForwardListItem> {
        let target = self.delete_forward_target?;
        let profile = self.profile_by_id(target.profile_id)?;
        let forward = profile.forwards.get(target.forward_index)?;
        let status = self.forward_runtime_status(profile.id, target.forward_index);

        Some(ForwardListItem::new(profile, forward, status))
    }

    pub fn configured_forward_count(&self) -> usize {
        self.config
            .profiles
            .iter()
            .map(|profile| profile.forwards.len())
            .sum()
    }

    pub fn active_forward_count(&self) -> usize {
        self.sessions
            .iter()
            .map(|session| {
                session
                    .profile()
                    .forwards
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| {
                        session
                            .forward_status(*index)
                            .is_some_and(|status| status.state() == ForwardRuntimeState::Active)
                    })
                    .count()
            })
            .sum()
    }

    fn forward_runtime_status(&self, profile_id: Uuid, index: usize) -> ForwardRuntimeStatus {
        if let Some(session) = self
            .active_session
            .and_then(|session_index| self.sessions.get(session_index))
            .filter(|session| session.profile().id == profile_id)
            && let Some(status) = session.forward_status(index)
        {
            return status;
        }

        self.sessions
            .iter()
            .rev()
            .find(|session| session.profile().id == profile_id)
            .and_then(|session| session.forward_status(index))
            .unwrap_or_else(ForwardRuntimeStatus::configured)
    }

    fn profile_by_id(&self, profile_id: Uuid) -> Option<&Profile> {
        self.config
            .profiles
            .iter()
            .find(|profile| profile.id == profile_id)
    }
}
