use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{List, ListItem, ListState, Paragraph, Wrap},
};

use crate::{
    app::{App, FocusArea},
    ssh::rule_summary,
};

use super::style::{ACTIVE_BORDER, MUTED, SUCCESS, panel_block};

pub(super) fn draw_profile_list(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let focused = app.focus() == FocusArea::Hosts;
    let block = panel_block("Profiles", focused);
    let profile_items = app.profile_items();

    let items = if profile_items.is_empty() {
        let message = if app.total_profile_count() == 0 {
            "No profiles yet"
        } else {
            "No profiles match search"
        };

        vec![ListItem::new(vec![
            Line::from(Span::styled(message, Style::default().fg(MUTED))),
            Line::from(Span::styled(
                "n create  / search  u clear",
                Style::default().fg(MUTED),
            )),
        ])]
    } else {
        profile_items
            .iter()
            .map(|profile| {
                let metadata = if profile.metadata().is_empty() {
                    "no group or tags".to_string()
                } else {
                    profile.metadata().to_string()
                };

                ListItem::new(vec![
                    Line::from(Span::styled(
                        profile.name().to_string(),
                        Style::default().add_modifier(Modifier::BOLD),
                    )),
                    Line::from(Span::styled(
                        profile.target().to_string(),
                        Style::default().fg(Color::White),
                    )),
                    Line::from(Span::styled(metadata, Style::default().fg(MUTED))),
                ])
            })
            .collect()
    };

    let list = List::new(items)
        .block(block)
        .highlight_style(Style::default().bg(ACTIVE_BORDER).fg(Color::Black))
        .highlight_symbol("> ");

    let mut state = ListState::default();
    state.select(app.selected_profile_index());

    frame.render_stateful_widget(list, area, &mut state);
}

pub(super) fn draw_profile_detail(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let mut lines = vec![
        Line::from(vec![
            Span::styled("ant-ssh", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" SSH session foundation"),
        ]),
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
            Span::styled("Size:    ", Style::default().fg(MUTED)),
            Span::raw(format!(
                "{}x{}",
                app.viewport().columns(),
                app.viewport().rows()
            )),
        ]),
    ];

    if !app.search_query().is_empty() {
        lines.push(Line::from(vec![
            Span::styled("Search:  ", Style::default().fg(MUTED)),
            Span::raw(app.search_query().to_string()),
            Span::styled(
                format!(
                    "  {} of {}",
                    app.visible_profile_count(),
                    app.total_profile_count()
                ),
                Style::default().fg(MUTED),
            ),
        ]));
    }

    lines.push(Line::from(""));

    if let Some(profile) = app.selected_profile() {
        lines.extend([
            Line::from(vec![
                Span::styled("Profile: ", Style::default().fg(MUTED)),
                Span::styled(
                    profile.name.clone(),
                    Style::default().add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::styled("Target:  ", Style::default().fg(MUTED)),
                Span::raw(profile.target_label()),
            ]),
            Line::from(vec![
                Span::styled("Group:   ", Style::default().fg(MUTED)),
                Span::raw(
                    app.selected_profile_group_name()
                        .unwrap_or("none")
                        .to_string(),
                ),
            ]),
            Line::from(vec![
                Span::styled("Tags:    ", Style::default().fg(MUTED)),
                Span::raw(if profile.tags.is_empty() {
                    "none".to_string()
                } else {
                    profile.tags.join(", ")
                }),
            ]),
            Line::from(vec![
                Span::styled("Reconnect: ", Style::default().fg(MUTED)),
                Span::styled(
                    if profile.reconnect.enabled {
                        "enabled"
                    } else {
                        "disabled"
                    },
                    if profile.reconnect.enabled {
                        Style::default().fg(SUCCESS)
                    } else {
                        Style::default().fg(MUTED)
                    },
                ),
            ]),
            Line::from(vec![
                Span::styled("Retry:   ", Style::default().fg(MUTED)),
                Span::raw(format!(
                    "max={} initial={}ms max_delay={}ms backoff={}",
                    profile
                        .reconnect
                        .max_attempts
                        .map(|attempts| attempts.to_string())
                        .unwrap_or_else(|| "unlimited".to_string()),
                    profile.reconnect.initial_delay_ms,
                    profile.reconnect.max_delay_ms,
                    profile.reconnect.backoff_multiplier
                )),
            ]),
            Line::from(vec![
                Span::styled("Forwards: ", Style::default().fg(MUTED)),
                Span::raw(if profile.forwards.is_empty() {
                    "none".to_string()
                } else {
                    format!("{} configured", profile.forwards.len())
                }),
            ]),
        ]);

        for forward in profile.forwards.iter().take(3) {
            lines.push(Line::from(vec![
                Span::styled("          ", Style::default().fg(MUTED)),
                Span::raw(rule_summary(forward)),
            ]));
        }

        if profile.forwards.len() > 3 {
            lines.push(Line::from(Span::styled(
                format!("          +{} more", profile.forwards.len() - 3),
                Style::default().fg(MUTED),
            )));
        }
    } else {
        lines.push(Line::from(Span::styled(
            "Create a profile with n, then edit it with e.",
            Style::default().fg(MUTED),
        )));
    }

    lines.extend([
        Line::from(""),
        Line::from(Span::styled(
            "Enter starts an OpenSSH session. Press f to manage forwards.",
            Style::default().fg(MUTED),
        )),
    ]);

    let paragraph = Paragraph::new(lines)
        .block(panel_block(
            "Profile Detail",
            app.focus() == FocusArea::Sessions,
        ))
        .wrap(Wrap { trim: false });

    frame.render_widget(paragraph, area);
}
