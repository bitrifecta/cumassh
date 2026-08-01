use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};

use super::style::{ACTIVE_BORDER, centered_rect};

pub(super) fn draw_help_modal(frame: &mut Frame<'_>, area: Rect) {
    let popup = centered_rect(64, 62, area);
    frame.render_widget(Clear, popup);

    let lines = vec![
        Line::from(vec![Span::styled(
            "Keyboard",
            Style::default().add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from("? / F1       open or close help"),
        Line::from(":            command palette"),
        Line::from("o            switch session"),
        Line::from("x            diagnostics"),
        Line::from("i            preview ~/.ssh/config import"),
        Line::from("q / Ctrl-C    quit"),
        Line::from("Ctrl-B       hide/show profile sidebar"),
        Line::from("Tab          next focus area"),
        Line::from("Shift-Tab    previous focus area"),
        Line::from("j/k          move profile selection"),
        Line::from("/            search profiles"),
        Line::from("u            clear search"),
        Line::from("f            open forwarding panel"),
        Line::from("n            create profile"),
        Line::from("a            add forwarding rule"),
        Line::from("e/d          edit/delete focused item"),
        Line::from("E/D          edit/delete selected profile"),
        Line::from("s            start/stop selected profile forwards"),
        Line::from("Enter        start selected profile connection"),
        Line::from(""),
        Line::from(vec![Span::styled(
            "Forwarding",
            Style::default().add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from("j/k          move forwarding selection"),
        Line::from("a            add rule to selected profile"),
        Line::from("e            edit selected rule"),
        Line::from("d            delete selected rule"),
        Line::from("s            start/stop hidden forwarding"),
        Line::from("Enter        start/stop hidden forwarding"),
        Line::from(""),
        Line::from(vec![Span::styled(
            "Session",
            Style::default().add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from("Ctrl-G       return focus to profiles"),
        Line::from("Ctrl-B       hide/show profile sidebar"),
        Line::from("Ctrl-W       close active session"),
        Line::from("r            reconnect stopped session"),
        Line::from("Esc          cancel pending reconnect"),
        Line::from("Alt-O        switch session"),
        Line::from("Alt-E/D      edit/delete selected profile"),
        Line::from("Alt-P/F/S    focus profiles/forwards/sessions"),
        Line::from("Alt-Left     previous session tab"),
        Line::from("Alt-Right    next session tab"),
        Line::from("Alt-PgUp/Dn  scroll terminal page"),
        Line::from(""),
        Line::from("Ctrl-T       local session command prefix"),
        Line::from("Ctrl-T Tab   next focus area from session"),
        Line::from("Ctrl-T p/h   focus profiles from session"),
        Line::from("Ctrl-T f     focus forwarding from session"),
        Line::from("Ctrl-T o     switch session from session"),
        Line::from("Ctrl-T Ctrl-B send Ctrl-B to remote"),
        Line::from("Ctrl-T ←/→   previous/next session tab"),
        Line::from("Ctrl-T PgUp  scroll terminal up"),
        Line::from("Ctrl-T PgDn  scroll terminal down"),
        Line::from("Ctrl-T End   return terminal to live output"),
        Line::from("Mouse wheel  scroll active terminal history"),
        Line::from(""),
        Line::from(vec![Span::styled(
            "Profile Form",
            Style::default().add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from("Tab / Enter  next field"),
        Line::from("Shift-Tab    previous field"),
        Line::from("Space        toggle reconnect"),
        Line::from("F2 / Ctrl-S  save"),
        Line::from("Esc          cancel"),
    ];

    let block = Block::default()
        .title("Help")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(ACTIVE_BORDER));

    let paragraph = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: false });

    frame.render_widget(paragraph, popup);
}
