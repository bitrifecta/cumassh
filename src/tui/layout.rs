use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
};

use crate::app::App;

pub fn draw(frame: &mut Frame<'_>, app: &App) {
    let root = frame.area();
    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(8), Constraint::Length(1)])
        .split(root);

    draw_workspace(frame, app, sections[0]);
    crate::tui::status_bar::draw_status_bar(frame, app, sections[1]);

    if let Some(modal) = app.modal() {
        crate::tui::modals::draw_modal(frame, app, modal, root);
    }
}

fn draw_workspace(frame: &mut Frame<'_>, app: &App, area: Rect) {
    if !app.profile_sidebar_visible() {
        crate::tui::sessions_panel::draw_session_workspace(frame, app, area);
        return;
    }

    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(38), Constraint::Min(20)])
        .split(area);

    crate::tui::profiles::draw_profile_list(frame, app, columns[0]);
    crate::tui::sessions_panel::draw_session_workspace(frame, app, columns[1]);
}
