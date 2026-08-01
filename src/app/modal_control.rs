use crate::app::{App, Modal};

impl App {
    pub(super) fn submit_modal(&mut self) {
        match self.modal {
            Some(Modal::Help) => self.cancel_modal(),
            Some(Modal::CommandPalette) => self.execute_selected_command(),
            Some(Modal::SessionSwitcher) => self.activate_selected_session(),
            Some(Modal::Diagnostics) => self.cancel_modal(),
            Some(Modal::Search) => {
                self.modal = None;
                self.status_message = self.search_status_message();
            }
            Some(Modal::ProfileForm) => self.save_profile_form(),
            Some(Modal::ForwardForm) => self.save_forward_form(),
            Some(Modal::ConfirmDelete) => self.delete_selected_profile(),
            Some(Modal::ConfirmDeleteForward) => self.delete_selected_forward(),
            Some(Modal::ConfirmQuit) => self.confirm_quit(),
            Some(Modal::ImportPreview) => self.import_previewed_profiles(),
            None => {}
        }
    }

    pub(super) fn cancel_modal(&mut self) {
        match self.modal {
            Some(Modal::CommandPalette) => {
                self.command_palette = None;
                self.status_message = "command palette closed".to_string();
            }
            Some(Modal::SessionSwitcher) => {
                self.session_switcher = None;
                self.status_message = "session switcher closed".to_string();
            }
            Some(Modal::ProfileForm) => {
                self.form = None;
                self.status_message = "profile changes discarded".to_string();
            }
            Some(Modal::ForwardForm) => {
                self.forward_form = None;
                self.status_message = "forward changes discarded".to_string();
            }
            Some(Modal::ConfirmDelete) => {
                self.delete_target = None;
                self.status_message = "delete canceled".to_string();
            }
            Some(Modal::ConfirmDeleteForward) => {
                self.delete_forward_target = None;
                self.status_message = "forward delete canceled".to_string();
            }
            Some(Modal::ConfirmQuit) => {
                self.status_message = "quit canceled".to_string();
            }
            Some(Modal::ImportPreview) => {
                self.import_preview = None;
                self.status_message = "SSH config import canceled".to_string();
            }
            Some(Modal::Search) => {
                self.status_message = self.search_status_message();
            }
            Some(Modal::Diagnostics) => {
                self.status_message = "diagnostics closed".to_string();
            }
            Some(Modal::Help) | None => {
                self.status_message = "ready".to_string();
            }
        }

        self.modal = None;
    }

    pub(super) fn input_character(&mut self, character: char) {
        match self.modal {
            Some(Modal::Search) => {
                if !character.is_control() {
                    self.search_query.push(character);
                    self.refresh_visible_profiles();
                    self.status_message = self.search_status_message();
                }
            }
            Some(Modal::CommandPalette) => {
                if let Some(palette) = self.command_palette.as_mut() {
                    palette.push_character(character);
                }
            }
            Some(Modal::ProfileForm) => {
                if let Some(form) = self.form.as_mut() {
                    form.push_character(character);
                }
            }
            Some(Modal::ForwardForm) => {
                if let Some(form) = self.forward_form.as_mut() {
                    form.push_character(character);
                }
            }
            _ => {}
        }
    }

    pub(super) fn input_backspace(&mut self) {
        match self.modal {
            Some(Modal::Search) => {
                self.search_query.pop();
                self.refresh_visible_profiles();
                self.status_message = self.search_status_message();
            }
            Some(Modal::CommandPalette) => {
                if let Some(palette) = self.command_palette.as_mut() {
                    palette.backspace();
                }
            }
            Some(Modal::ProfileForm) => {
                if let Some(form) = self.form.as_mut() {
                    form.backspace();
                }
            }
            Some(Modal::ForwardForm) => {
                if let Some(form) = self.forward_form.as_mut() {
                    form.backspace();
                }
            }
            _ => {}
        }
    }

    pub(super) fn next_form_field(&mut self) {
        match self.modal {
            Some(Modal::ProfileForm) => {
                if let Some(form) = self.form.as_mut() {
                    form.next_field();
                }
            }
            Some(Modal::ForwardForm) => {
                if let Some(form) = self.forward_form.as_mut() {
                    form.next_field();
                }
            }
            Some(Modal::CommandPalette) => {
                if let Some(palette) = self.command_palette.as_mut() {
                    palette.next();
                }
            }
            Some(Modal::SessionSwitcher) => self.next_session_switcher(),
            _ => {}
        }
    }

    pub(super) fn previous_form_field(&mut self) {
        match self.modal {
            Some(Modal::ProfileForm) => {
                if let Some(form) = self.form.as_mut() {
                    form.previous_field();
                }
            }
            Some(Modal::ForwardForm) => {
                if let Some(form) = self.forward_form.as_mut() {
                    form.previous_field();
                }
            }
            Some(Modal::CommandPalette) => {
                if let Some(palette) = self.command_palette.as_mut() {
                    palette.previous();
                }
            }
            Some(Modal::SessionSwitcher) => self.previous_session_switcher(),
            _ => {}
        }
    }

    pub(super) fn toggle_form_value(&mut self) {
        match self.modal {
            Some(Modal::ProfileForm) => {
                if let Some(form) = self.form.as_mut() {
                    form.toggle_current_field();
                }
            }
            Some(Modal::ForwardForm) => {
                if let Some(form) = self.forward_form.as_mut() {
                    form.toggle_current_field();
                }
            }
            _ => {}
        }
    }
}
