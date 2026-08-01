use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};

use crate::app::App;

use super::style::{ACTIVE_BORDER, DANGER, MUTED, SUCCESS, centered_rect};

pub(super) fn draw_import_preview_modal(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let popup = centered_rect(78, 72, area);
    frame.render_widget(Clear, popup);

    let mut lines = vec![
        Line::from(vec![Span::styled(
            "SSH Config Import Preview",
            Style::default().add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Source: ", Style::default().fg(MUTED)),
            Span::raw("~/.ssh/config"),
        ]),
        Line::from(vec![
            Span::styled("Found:  ", Style::default().fg(MUTED)),
            Span::raw(format!(
                "{} profile candidate(s)",
                app.import_preview_count()
            )),
        ]),
        Line::from(""),
    ];

    let items = app.import_preview_items();

    if items.is_empty() {
        lines.push(Line::from(Span::styled(
            "No literal Host entries are available to import.",
            Style::default().fg(MUTED),
        )));
    } else {
        for item in items.iter().take(9) {
            let status_style = if item.status() == "import" {
                Style::default().fg(SUCCESS)
            } else {
                Style::default().fg(DANGER)
            };

            lines.push(Line::from(vec![
                Span::styled(format!("{:<14}", item.status()), status_style),
                Span::styled(
                    item.name().to_string(),
                    Style::default().add_modifier(Modifier::BOLD),
                ),
                Span::styled("  ", Style::default().fg(MUTED)),
                Span::raw(item.target().to_string()),
            ]));

            for warning in item.warnings().iter().take(2) {
                lines.push(Line::from(vec![
                    Span::raw("              "),
                    Span::styled(warning.to_string(), Style::default().fg(MUTED)),
                ]));
            }
        }

        if items.len() > 9 {
            lines.push(Line::from(Span::styled(
                format!("+{} more candidate(s)", items.len() - 9),
                Style::default().fg(MUTED),
            )));
        }
    }

    if !app.import_preview_skipped().is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(vec![Span::styled(
            "Skipped",
            Style::default().add_modifier(Modifier::BOLD),
        )]));

        for skipped in app.import_preview_skipped().iter().take(4) {
            lines.push(Line::from(Span::styled(
                skipped.to_string(),
                Style::default().fg(MUTED),
            )));
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Enter or i imports non-duplicate profiles. Esc cancels.",
        Style::default().fg(MUTED),
    )));

    let block = Block::default()
        .title("Import Preview")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(ACTIVE_BORDER));

    frame.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false }),
        popup,
    );
}
