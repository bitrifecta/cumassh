use std::time::Instant;

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{List, ListItem, ListState, Paragraph, Wrap},
};

use crate::app::{App, FocusArea, sessions::Session};

use super::{
    profiles::draw_profile_detail,
    style::{ACTIVE_BORDER, DANGER, MUTED, SUCCESS, panel_block, panel_block_owned},
};

pub(super) fn draw_session_workspace(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(5)])
        .split(area);

    draw_session_tabs(frame, app, rows[0]);
    draw_terminal_panel(frame, app, rows[1]);
}

fn draw_session_tabs(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let focused = app.focus() == FocusArea::Sessions;
    let sessions = app.session_summaries();
    let content = if sessions.is_empty() {
        Line::from(Span::styled(
            "No active sessions",
            Style::default().fg(MUTED),
        ))
    } else {
        let spans = sessions
            .iter()
            .flat_map(|session| {
                let name_style = if session.active() {
                    Style::default()
                        .fg(Color::Black)
                        .bg(ACTIVE_BORDER)
                        .add_modifier(Modifier::BOLD)
                } else if session.dirty() {
                    Style::default().fg(SUCCESS).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().add_modifier(Modifier::BOLD)
                };

                [
                    Span::styled(format!(" {} ", session.name()), name_style),
                    Span::styled(format!("{}  ", session.state()), Style::default().fg(MUTED)),
                ]
            })
            .collect::<Vec<_>>();
        Line::from(spans)
    };

    let paragraph = Paragraph::new(content)
        .block(panel_block("Sessions", focused))
        .alignment(Alignment::Left);

    frame.render_widget(paragraph, area);
}

fn draw_terminal_panel(frame: &mut Frame<'_>, app: &App, area: Rect) {
    if app.focus() == FocusArea::Forwarding {
        draw_forwarding_panel(frame, app, area);
        return;
    }

    if let Some(session) = app.active_session() {
        draw_active_terminal(frame, app, session, area);
        return;
    }

    draw_profile_detail(frame, app, area);
}

fn draw_forwarding_panel(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let focused = app.focus() == FocusArea::Forwarding;
    let items = app.forwarding_items();

    let rows = if items.is_empty() {
        let message = if app.selected_profile().is_some() {
            "No forwarding rules for selected profile"
        } else {
            "Select a profile to manage forwards"
        };

        vec![ListItem::new(vec![
            Line::from(Span::styled(message, Style::default().fg(MUTED))),
            Line::from(Span::styled(
                "a add  e edit  d delete  s start/stop",
                Style::default().fg(MUTED),
            )),
        ])]
    } else {
        items
            .iter()
            .map(|item| {
                let status_style = match item.status() {
                    "active" => Style::default().fg(SUCCESS).add_modifier(Modifier::BOLD),
                    "failed" => Style::default().fg(DANGER).add_modifier(Modifier::BOLD),
                    "starting" | "reconnecting" => Style::default().fg(ACTIVE_BORDER),
                    _ => Style::default().fg(MUTED),
                };

                let mut lines = vec![
                    Line::from(vec![
                        Span::styled(
                            format!("{:<8}", item.direction()),
                            Style::default().add_modifier(Modifier::BOLD),
                        ),
                        Span::raw(item.summary().to_string()),
                    ]),
                    Line::from(vec![
                        Span::styled("bind ", Style::default().fg(MUTED)),
                        Span::raw(item.bind().to_string()),
                        Span::styled("  target ", Style::default().fg(MUTED)),
                        Span::raw(item.target().to_string()),
                    ]),
                    Line::from(vec![
                        Span::styled("status ", Style::default().fg(MUTED)),
                        Span::styled(item.status().to_string(), status_style),
                    ]),
                ];

                if let Some(message) = item.message() {
                    lines.push(Line::from(Span::styled(
                        message.to_string(),
                        Style::default().fg(DANGER),
                    )));
                }

                ListItem::new(lines)
            })
            .collect()
    };

    let title = app
        .selected_profile()
        .map(|profile| format!("Forwarding - {}", profile.name))
        .unwrap_or_else(|| "Forwarding".to_string());

    let list = List::new(rows)
        .block(panel_block_owned(title, focused))
        .highlight_style(Style::default().bg(ACTIVE_BORDER).fg(Color::Black))
        .highlight_symbol("> ");

    let mut state = ListState::default();
    state.select(app.selected_forward_index());

    frame.render_stateful_widget(list, area, &mut state);
}

fn draw_active_terminal(frame: &mut Frame<'_>, app: &App, session: &Session, area: Rect) {
    let focused = app.focus() == FocusArea::Sessions;
    let now = Instant::now();
    let title = if session.screen().scrollback() == 0 {
        format!(
            "Terminal - {} ({})",
            session.profile().name,
            session.state_label(now)
        )
    } else {
        format!(
            "Terminal - {} (scrollback +{} rows)",
            session.profile().name,
            session.screen().scrollback()
        )
    };
    let block = panel_block_owned(title, focused);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let lines = session
        .screen()
        .lines(inner.height, inner.width)
        .into_iter()
        .map(Line::from)
        .collect::<Vec<_>>();

    let lines = if lines.is_empty() {
        vec![Line::from(Span::styled(
            "Waiting for remote output...",
            Style::default().fg(MUTED),
        ))]
    } else {
        lines
    };

    frame.render_widget(
        Paragraph::new(lines)
            .style(Style::default().fg(Color::White))
            .wrap(Wrap { trim: false }),
        inner,
    );

    if inner.height > 0 {
        let footer = if session.screen().scrollback() == 0 {
            session.last_message().to_string()
        } else {
            format!(
                "scrollback +{} rows - Ctrl-T End returns to live output",
                session.screen().scrollback()
            )
        };

        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(footer, Style::default().fg(MUTED)))),
            Rect {
                x: inner.x,
                y: inner.y + inner.height.saturating_sub(1),
                width: inner.width,
                height: 1,
            },
        );
    }

    if focused && session.screen().scrollback() == 0 && !session.screen().hide_cursor() {
        let (row, column) = session.screen().cursor_position();
        if row < inner.height && column < inner.width {
            frame.set_cursor_position((inner.x + column, inner.y + row));
        }
    }
}
