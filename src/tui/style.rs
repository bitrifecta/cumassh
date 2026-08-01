use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders},
};

pub(super) const ACTIVE_BORDER: Color = Color::Rgb(86, 156, 214);
pub(super) const DANGER: Color = Color::Rgb(224, 92, 92);
pub(super) const MUTED: Color = Color::Rgb(142, 148, 160);
pub(super) const STATUS_BG: Color = Color::Rgb(34, 40, 49);
pub(super) const SUCCESS: Color = Color::Rgb(91, 168, 111);

pub(super) fn panel_block(title: &'static str, focused: bool) -> Block<'static> {
    panel_block_owned(title.to_string(), focused)
}

pub(super) fn panel_block_owned(title: String, focused: bool) -> Block<'static> {
    let border_style = if focused {
        Style::default().fg(ACTIVE_BORDER)
    } else {
        Style::default().fg(MUTED)
    };

    Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(border_style)
}

pub(super) fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1]);

    horizontal[1]
}
