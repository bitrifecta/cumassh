use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};

use crate::app::App;

use super::style::{DANGER, MUTED, centered_rect};

pub(super) fn draw_confirm_delete_modal(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let popup = centered_rect(50, 24, area);
    frame.render_widget(Clear, popup);

    let mut lines = Vec::new();

    if let Some(profile) = app.delete_target_profile() {
        lines.push(Line::from(vec![
            Span::styled("Delete: ", Style::default().fg(DANGER)),
            Span::styled(
                profile.name.clone(),
                Style::default().add_modifier(Modifier::BOLD),
            ),
        ]));
        lines.push(Line::from(profile.target_label()));
    } else {
        lines.push(Line::from("Profile no longer exists."));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "y confirms, n or Esc cancels.",
        Style::default().fg(MUTED),
    )));

    let block = Block::default()
        .title("Confirm Delete")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(DANGER));

    frame.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false }),
        popup,
    );
}

pub(super) fn draw_confirm_delete_forward_modal(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let popup = centered_rect(58, 26, area);
    frame.render_widget(Clear, popup);

    let mut lines = Vec::new();

    if let Some(forward) = app.delete_target_forward() {
        lines.push(Line::from(vec![
            Span::styled("Delete: ", Style::default().fg(DANGER)),
            Span::styled(
                forward.summary().to_string(),
                Style::default().add_modifier(Modifier::BOLD),
            ),
        ]));
        lines.push(Line::from(vec![
            Span::styled("Profile: ", Style::default().fg(MUTED)),
            Span::raw(forward.profile_name().to_string()),
        ]));
    } else {
        lines.push(Line::from("Forwarding rule no longer exists."));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "y confirms, n or Esc cancels.",
        Style::default().fg(MUTED),
    )));

    let block = Block::default()
        .title("Confirm Forward Delete")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(DANGER));

    frame.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false }),
        popup,
    );
}

pub(super) fn draw_confirm_quit_modal(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let popup = centered_rect(52, 24, area);
    frame.render_widget(Clear, popup);

    let lines = vec![
        Line::from(vec![Span::styled(
            "Active sessions are still open.",
            Style::default().fg(DANGER).add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from(format!(
            "{} active SSH connection(s) will be closed when CumaSSH exits.",
            app.active_connection_count()
        )),
        Line::from(""),
        Line::from(Span::styled(
            "y quits, n or Esc cancels.",
            Style::default().fg(MUTED),
        )),
    ];

    let block = Block::default()
        .title("Confirm Quit")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(DANGER));

    frame.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false }),
        popup,
    );
}
