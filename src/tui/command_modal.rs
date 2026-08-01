use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState},
};

use crate::app::App;

use super::style::{ACTIVE_BORDER, MUTED, centered_rect};

pub(super) fn draw_command_palette_modal(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let Some(palette) = app.command_palette() else {
        return;
    };

    let popup = centered_rect(58, 44, area);
    frame.render_widget(Clear, popup);

    let commands = palette.filtered_commands();
    let items = if commands.is_empty() {
        vec![ListItem::new(Line::from(Span::styled(
            "No commands match",
            Style::default().fg(MUTED),
        )))]
    } else {
        commands
            .iter()
            .map(|command| ListItem::new(Line::from(command.label())))
            .collect()
    };

    let title = if palette.query().is_empty() {
        "Command Palette".to_string()
    } else {
        format!("Command Palette - {}", palette.query())
    };

    let list = List::new(items)
        .block(
            Block::default()
                .title(title)
                .borders(Borders::ALL)
                .border_style(Style::default().fg(ACTIVE_BORDER)),
        )
        .highlight_style(Style::default().bg(ACTIVE_BORDER).fg(Color::Black))
        .highlight_symbol("> ");

    let mut state = ListState::default();
    state.select(palette.selected_index());

    frame.render_stateful_widget(list, popup, &mut state);
}
