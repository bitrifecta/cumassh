use ratatui::{Frame, layout::Rect};

use crate::app::{App, Modal};

use super::{
    command_modal::draw_command_palette_modal,
    confirm_modals::{
        draw_confirm_delete_forward_modal, draw_confirm_delete_modal, draw_confirm_quit_modal,
    },
    diagnostics_modal::draw_diagnostics_modal,
    form_modals::{draw_forward_form_modal, draw_profile_form_modal, draw_search_modal},
    help_modal::draw_help_modal,
    import_modal::draw_import_preview_modal,
    session_switch_modal::draw_session_switch_modal,
};

pub(super) fn draw_modal(frame: &mut Frame<'_>, app: &App, modal: Modal, area: Rect) {
    match modal {
        Modal::Help => draw_help_modal(frame, area),
        Modal::CommandPalette => draw_command_palette_modal(frame, app, area),
        Modal::SessionSwitcher => draw_session_switch_modal(frame, app, area),
        Modal::Diagnostics => draw_diagnostics_modal(frame, app, area),
        Modal::Search => draw_search_modal(frame, app, area),
        Modal::ProfileForm => draw_profile_form_modal(frame, app, area),
        Modal::ForwardForm => draw_forward_form_modal(frame, app, area),
        Modal::ConfirmDelete => draw_confirm_delete_modal(frame, app, area),
        Modal::ConfirmDeleteForward => draw_confirm_delete_forward_modal(frame, app, area),
        Modal::ConfirmQuit => draw_confirm_quit_modal(frame, app, area),
        Modal::ImportPreview => draw_import_preview_modal(frame, app, area),
    }
}
