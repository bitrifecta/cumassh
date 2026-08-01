use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState},
};

use crate::app::App;

use super::style::{ACTIVE_BORDER, MUTED, SUCCESS, centered_rect};

pub(super) fn draw_session_switch_modal(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let Some(switcher) = app.session_switcher() else {
        return;
    };

    let popup = centered_rect(62, 48, area);
    frame.render_widget(Clear, popup);

    let sessions = app.session_switch_items();
    let items = if sessions.is_empty() {
        vec![ListItem::new(Line::from(Span::styled(
            "No terminal sessions open",
            Style::default().fg(MUTED),
        )))]
    } else {
        sessions
            .iter()
            .map(|session| {
                let active_label = if session.active() { "active" } else { "open" };
                let active_style = if session.active() {
                    Style::default().fg(SUCCESS).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(MUTED)
                };

                ListItem::new(vec![
                    Line::from(vec![
                        Span::styled(
                            session.name().to_string(),
                            Style::default().add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(format!("  {active_label}"), active_style),
                    ]),
                    Line::from(vec![
                        Span::styled(session.target().to_string(), Style::default().fg(MUTED)),
                        Span::styled("  ", Style::default().fg(MUTED)),
                        Span::styled(session.state().to_string(), Style::default().fg(MUTED)),
                    ]),
                ])
            })
            .collect()
    };

    let list = List::new(items)
        .block(
            Block::default()
                .title("Switch Session")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(ACTIVE_BORDER)),
        )
        .highlight_style(Style::default().bg(ACTIVE_BORDER).fg(Color::Black))
        .highlight_symbol("> ");

    let mut state = ListState::default();
    state.select(Some(switcher.selected_index()));

    frame.render_stateful_widget(list, popup, &mut state);
}
