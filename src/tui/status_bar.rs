use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::app::App;

use super::style::{ACTIVE_BORDER, MUTED, STATUS_BG};

pub(super) fn draw_status_bar(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let line = Line::from(vec![
        Span::styled(
            " ant-ssh ",
            Style::default()
                .bg(ACTIVE_BORDER)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!(" focus:{} ", app.focus().label()),
            Style::default().bg(STATUS_BG).fg(Color::White),
        ),
        Span::styled(
            format!(
                " profiles:{}/{}:{} ",
                app.visible_profile_count(),
                app.total_profile_count(),
                app.config_status().load_state()
            ),
            Style::default().bg(STATUS_BG).fg(Color::White),
        ),
        Span::styled(
            format!(" sessions:{} ", app.active_session_count()),
            Style::default().bg(STATUS_BG).fg(Color::White),
        ),
        Span::styled(
            format!(
                " side:{} ",
                if app.profile_sidebar_visible() {
                    "on"
                } else {
                    "off"
                }
            ),
            Style::default().bg(STATUS_BG).fg(Color::White),
        ),
        Span::styled(
            format!(
                " forwards:{}/{} ",
                app.active_forward_count(),
                app.configured_forward_count()
            ),
            Style::default().bg(STATUS_BG).fg(Color::White),
        ),
        Span::styled(
            format!(" ticks:{} ", app.tick_count()),
            Style::default().bg(STATUS_BG).fg(MUTED),
        ),
        Span::styled(
            app.status_message().to_string(),
            Style::default().bg(STATUS_BG).fg(Color::White),
        ),
    ]);

    frame.render_widget(
        Paragraph::new(line).style(Style::default().bg(STATUS_BG)),
        area,
    );
}
