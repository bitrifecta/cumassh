use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};

use crate::app::App;

use super::style::{ACTIVE_BORDER, DANGER, MUTED, centered_rect};

pub(super) fn draw_diagnostics_modal(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let popup = centered_rect(76, 70, area);
    frame.render_widget(Clear, popup);

    let mut lines = vec![
        Line::from(vec![Span::styled(
            "Diagnostics",
            Style::default().add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Backend: ", Style::default().fg(MUTED)),
            Span::raw(app.backend_status().name()),
            Span::raw(" / "),
            Span::raw(app.backend_status().mode_label()),
        ]),
        Line::from(vec![
            Span::styled("Config:  ", Style::default().fg(MUTED)),
            Span::raw(app.config_status().path_label()),
        ]),
        Line::from(vec![
            Span::styled("Loaded:  ", Style::default().fg(MUTED)),
            Span::raw(app.config_status().load_state()),
        ]),
        Line::from(vec![
            Span::styled("Started: ", Style::default().fg(MUTED)),
            Span::raw(format!("{:?}", app.diagnostics_started_at())),
        ]),
        Line::from(vec![
            Span::styled("Counts:  ", Style::default().fg(MUTED)),
            Span::raw(format!(
                "{} profile(s), {} session(s), {}/{} forward(s)",
                app.total_profile_count(),
                app.active_session_count(),
                app.active_forward_count(),
                app.configured_forward_count()
            )),
        ]),
    ];

    if let Some(warning) = app.config_permission_warning() {
        lines.push(Line::from(vec![
            Span::styled("Warning: ", Style::default().fg(DANGER)),
            Span::raw(warning),
        ]));
    }

    if let Some(session) = app.active_session() {
        lines.extend([
            Line::from(""),
            Line::from(vec![
                Span::styled("Active:  ", Style::default().fg(MUTED)),
                Span::raw(session.profile().name.clone()),
                Span::styled("  ", Style::default().fg(MUTED)),
                Span::raw(session.state().label()),
            ]),
            Line::from(vec![
                Span::styled("Message: ", Style::default().fg(MUTED)),
                Span::raw(session.last_message().to_string()),
            ]),
        ]);
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![Span::styled(
        "Recent Events",
        Style::default().add_modifier(Modifier::BOLD),
    )]));

    for event in app.diagnostic_events().iter().take(10) {
        lines.push(Line::from(vec![
            Span::styled(
                format!("#{} ", event.sequence()),
                Style::default().fg(MUTED),
            ),
            Span::styled(
                format!("{:<8}", event.category()),
                Style::default().fg(ACTIVE_BORDER),
            ),
            Span::raw(event.message().to_string()),
        ]));
    }

    if app.diagnostic_events().is_empty() {
        lines.push(Line::from(Span::styled(
            "No diagnostics recorded yet.",
            Style::default().fg(MUTED),
        )));
    }

    let block = Block::default()
        .title("Diagnostics")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(ACTIVE_BORDER));

    frame.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false }),
        popup,
    );
}
