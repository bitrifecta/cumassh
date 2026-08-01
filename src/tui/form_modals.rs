use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};

use crate::app::App;

use super::style::{ACTIVE_BORDER, DANGER, MUTED, SUCCESS, centered_rect};

pub(super) fn draw_search_modal(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let popup = centered_rect(56, 24, area);
    frame.render_widget(Clear, popup);

    let query = if app.search_query().is_empty() {
        Span::styled("<empty>", Style::default().fg(MUTED))
    } else {
        Span::raw(app.search_query().to_string())
    };

    let lines = vec![
        Line::from(vec![
            Span::styled("Query: ", Style::default().fg(MUTED)),
            query,
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Matches: ", Style::default().fg(MUTED)),
            Span::raw(format!(
                "{} of {}",
                app.visible_profile_count(),
                app.total_profile_count()
            )),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Enter keeps filter, Esc closes search, u clears it outside this modal.",
            Style::default().fg(MUTED),
        )),
    ];

    let block = Block::default()
        .title("Search Profiles")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(ACTIVE_BORDER));

    frame.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false }),
        popup,
    );
}

pub(super) fn draw_profile_form_modal(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let Some(form) = app.profile_form() else {
        return;
    };

    let popup = centered_rect(72, 78, area);
    frame.render_widget(Clear, popup);

    let mut lines = Vec::new();

    for field in form.fields() {
        let active = *field == form.active_field();
        let marker = if active { "> " } else { "  " };
        let value = form.field_value(*field);
        let value = if value.is_empty() {
            Span::styled("<empty>", Style::default().fg(MUTED))
        } else if field.is_toggle() {
            let enabled = value == "enabled";
            Span::styled(
                value,
                if enabled {
                    Style::default().fg(SUCCESS)
                } else {
                    Style::default().fg(MUTED)
                },
            )
        } else {
            Span::raw(value)
        };

        lines.push(Line::from(vec![
            Span::styled(
                marker,
                if active {
                    Style::default().fg(ACTIVE_BORDER)
                } else {
                    Style::default().fg(MUTED)
                },
            ),
            Span::styled(
                format!("{:<15}", field.label()),
                if active {
                    Style::default()
                        .fg(ACTIVE_BORDER)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(MUTED)
                },
            ),
            value,
        ]));
    }

    if !form.messages().is_empty() {
        lines.push(Line::from(""));

        for message in form.messages().iter().take(4) {
            lines.push(Line::from(Span::styled(
                message.to_string(),
                Style::default().fg(DANGER),
            )));
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "F2 saves, Esc cancels. Reconnect delays are milliseconds.",
        Style::default().fg(MUTED),
    )));

    let block = Block::default()
        .title(form.mode_label())
        .borders(Borders::ALL)
        .border_style(Style::default().fg(ACTIVE_BORDER));

    frame.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false }),
        popup,
    );
}

pub(super) fn draw_forward_form_modal(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let Some(form) = app.forwarding_form() else {
        return;
    };

    let popup = centered_rect(66, 48, area);
    frame.render_widget(Clear, popup);

    let mut lines = Vec::new();

    for field in form.fields() {
        let active = *field == form.active_field();
        let marker = if active { "> " } else { "  " };
        let value = form.field_value(*field);
        let value = if value.is_empty() {
            Span::styled("<empty>", Style::default().fg(MUTED))
        } else if field.is_toggle() {
            Span::styled(value, Style::default().fg(ACTIVE_BORDER))
        } else {
            Span::raw(value)
        };

        lines.push(Line::from(vec![
            Span::styled(
                marker,
                if active {
                    Style::default().fg(ACTIVE_BORDER)
                } else {
                    Style::default().fg(MUTED)
                },
            ),
            Span::styled(
                format!("{:<12}", field.label()),
                if active {
                    Style::default()
                        .fg(ACTIVE_BORDER)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(MUTED)
                },
            ),
            value,
        ]));
    }

    if !form.messages().is_empty() {
        lines.push(Line::from(""));

        for message in form.messages().iter().take(4) {
            lines.push(Line::from(Span::styled(
                message.to_string(),
                Style::default().fg(DANGER),
            )));
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Space cycles direction. F2 saves. Dynamic forwards ignore target fields.",
        Style::default().fg(MUTED),
    )));

    let block = Block::default()
        .title(form.mode_label())
        .borders(Borders::ALL)
        .border_style(Style::default().fg(ACTIVE_BORDER));

    frame.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false }),
        popup,
    );
}
