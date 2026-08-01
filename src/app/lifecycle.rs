use crate::{
    app::{
        App, Modal,
        commands::{CommandPaletteCommand, CommandPaletteState},
        sessions::SessionConnectionState,
    },
    config::preview_default_ssh_config,
};

impl App {
    pub(super) fn request_quit(&mut self) {
        let active_count = self.active_or_pending_session_count();

        if active_count == 0 {
            self.confirm_quit();
            return;
        }

        self.modal = Some(Modal::ConfirmQuit);
        self.status_message = format!("confirm quit with {active_count} active session(s)");
        self.record_diagnostic("quit", self.status_message.clone());
    }

    pub(super) fn confirm_quit(&mut self) {
        self.should_quit = true;
        self.record_diagnostic("quit", "quit confirmed");
    }

    fn active_or_pending_session_count(&self) -> usize {
        self.sessions
            .iter()
            .filter(|session| {
                matches!(
                    session.state(),
                    SessionConnectionState::Connecting
                        | SessionConnectionState::Connected
                        | SessionConnectionState::Reconnecting
                        | SessionConnectionState::Closing
                )
            })
            .count()
    }

    pub(super) fn open_command_palette(&mut self) {
        self.command_palette = Some(CommandPaletteState::new());
        self.modal = Some(Modal::CommandPalette);
        self.status_message = "command palette open".to_string();
        self.record_diagnostic("ui", "command palette open");
    }

    pub(super) fn execute_selected_command(&mut self) {
        let Some(command) = self
            .command_palette
            .as_ref()
            .and_then(CommandPaletteState::selected_command)
        else {
            self.status_message = "no command selected".to_string();
            return;
        };

        self.command_palette = None;
        self.modal = None;
        self.record_diagnostic("command", command.label());

        match command {
            CommandPaletteCommand::Help => {
                self.modal = Some(Modal::Help);
                self.status_message = "help open".to_string();
            }
            CommandPaletteCommand::ToggleProfileSidebar => self.toggle_profile_sidebar(),
            CommandPaletteCommand::SearchProfiles => self.open_search(),
            CommandPaletteCommand::CreateProfile => self.open_create_profile_form(),
            CommandPaletteCommand::SwitchSession => self.open_session_switcher(),
            CommandPaletteCommand::ForwardingPanel => self.open_forwarding_panel(),
            CommandPaletteCommand::Diagnostics => self.open_diagnostics(),
            CommandPaletteCommand::ImportSshConfig => self.open_ssh_import_preview(),
            CommandPaletteCommand::Quit => self.request_quit(),
        }
    }

    pub(super) fn open_diagnostics(&mut self) {
        self.modal = Some(Modal::Diagnostics);
        self.status_message = "diagnostics open".to_string();
        self.record_diagnostic("ui", "diagnostics open");
    }

    pub(super) fn open_ssh_import_preview(&mut self) {
        match preview_default_ssh_config() {
            Ok(preview) => {
                let import_count = preview.import_count();
                let skipped_count = preview.skipped().len();
                self.import_preview = Some(preview);
                self.modal = Some(Modal::ImportPreview);
                self.status_message = format!(
                    "SSH config preview: {import_count} importable, {skipped_count} skipped"
                );
                self.record_diagnostic("import", self.status_message.clone());
            }
            Err(error) => {
                self.import_preview = None;
                self.status_message = error.to_string();
                self.record_diagnostic("import", self.status_message.clone());
            }
        }
    }

    pub(super) fn import_previewed_profiles(&mut self) {
        let Some(preview) = self.import_preview.take() else {
            self.status_message = "no SSH config preview loaded".to_string();
            self.modal = None;
            return;
        };

        let mut config = self.config.clone();
        let group_id = config.ensure_group("Imported SSH Config");
        let mut imported = 0usize;
        let mut skipped = preview.skipped().len();

        for import in preview.imports().iter().cloned() {
            let mut profile = import.into_profile();

            if config
                .profiles
                .iter()
                .any(|existing| existing.name.eq_ignore_ascii_case(profile.name.trim()))
            {
                skipped = skipped.saturating_add(1);
                continue;
            }

            profile.group_id = group_id;
            config.profiles.push(profile);
            imported = imported.saturating_add(1);
        }

        config.prune_empty_groups();

        if let Err(error) = self.store.save(&config) {
            self.status_message = format!("SSH config import failed: {error}");
            self.record_diagnostic("import", self.status_message.clone());
            self.modal = None;
            return;
        }

        self.config = config;
        self.config_status = self.store.status_for(&self.config, false);
        self.refresh_visible_profiles();
        self.modal = None;
        self.status_message =
            format!("imported {imported} SSH config profile(s), skipped {skipped}");
        self.record_diagnostic("import", self.status_message.clone());
    }

    pub(super) fn record_diagnostic(
        &mut self,
        category: impl Into<String>,
        message: impl Into<String>,
    ) {
        self.diagnostics.push(category, message);
    }
}
