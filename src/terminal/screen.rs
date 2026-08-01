use super::Viewport;

const DEFAULT_SCROLLBACK_ROWS: usize = 10_000;

pub struct TerminalScreen {
    parser: vt100::Parser,
    viewport: Viewport,
}

impl std::fmt::Debug for TerminalScreen {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TerminalScreen")
            .field("viewport", &self.viewport)
            .finish_non_exhaustive()
    }
}

impl TerminalScreen {
    pub fn new(viewport: Viewport) -> Self {
        let viewport = viewport.clamp_minimum();

        Self {
            parser: vt100::Parser::new(
                viewport.rows(),
                viewport.columns(),
                DEFAULT_SCROLLBACK_ROWS,
            ),
            viewport,
        }
    }

    pub fn process(&mut self, bytes: &[u8]) {
        self.parser.process(bytes);
    }

    pub fn scrollback(&self) -> usize {
        self.parser.screen().scrollback()
    }

    pub fn scroll_up(&mut self, rows: usize) -> usize {
        let next = self.scrollback().saturating_add(rows.max(1));
        self.parser.screen_mut().set_scrollback(next);
        self.scrollback()
    }

    pub fn scroll_down(&mut self, rows: usize) -> usize {
        let next = self.scrollback().saturating_sub(rows.max(1));
        self.parser.screen_mut().set_scrollback(next);
        self.scrollback()
    }

    pub fn scroll_top(&mut self) -> usize {
        self.parser.screen_mut().set_scrollback(usize::MAX);
        self.scrollback()
    }

    pub fn scroll_bottom(&mut self) -> usize {
        self.parser.screen_mut().set_scrollback(0);
        self.scrollback()
    }

    pub fn resize(&mut self, viewport: Viewport) {
        let viewport = viewport.clamp_minimum();
        self.parser
            .screen_mut()
            .set_size(viewport.rows(), viewport.columns());
        self.viewport = viewport;
    }

    #[cfg(test)]
    pub fn viewport(&self) -> Viewport {
        self.viewport
    }

    pub fn application_cursor(&self) -> bool {
        self.parser.screen().application_cursor()
    }

    pub fn hide_cursor(&self) -> bool {
        self.parser.screen().hide_cursor()
    }

    pub fn cursor_position(&self) -> (u16, u16) {
        self.parser.screen().cursor_position()
    }

    pub fn lines(&self, max_rows: u16, max_columns: u16) -> Vec<String> {
        let width = max_columns.max(1).min(self.viewport.columns());
        let rows = usize::from(max_rows.max(1));

        self.parser
            .screen()
            .rows(0, width)
            .take(rows)
            .map(|line| line.trim_end().to_string())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{TerminalScreen, Viewport};

    #[test]
    fn parses_plain_terminal_output() {
        let mut screen = TerminalScreen::new(Viewport::new(20, 3));

        screen.process(b"hello\r\nworld");

        let lines = screen.lines(3, 20);
        assert!(lines.iter().any(|line| line.contains("hello")));
        assert!(lines.iter().any(|line| line.contains("world")));
    }

    #[test]
    fn resize_updates_screen_dimensions() {
        let mut screen = TerminalScreen::new(Viewport::new(20, 3));

        screen.resize(Viewport::new(10, 5));

        assert_eq!(screen.viewport(), Viewport::new(10, 5));
        assert_eq!(screen.lines(10, 10).len(), 5);
    }

    #[test]
    fn scrolls_through_scrollback() {
        let mut screen = TerminalScreen::new(Viewport::new(20, 3));

        for index in 0..6 {
            screen.process(format!("line {index}\r\n").as_bytes());
        }

        assert_eq!(screen.scrollback(), 0);
        assert!(screen.scroll_up(2) > 0);
        assert!(screen.lines(3, 20).iter().any(|line| line.contains("line")));
        assert_eq!(screen.scroll_bottom(), 0);
    }
}
