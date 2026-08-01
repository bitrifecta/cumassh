mod command_modal;
mod confirm_modals;
mod diagnostics_modal;
mod form_modals;
mod help_modal;
mod import_modal;
pub mod layout;
mod modals;
mod profiles;
mod session_switch_modal;
mod sessions_panel;
mod status_bar;
mod style;

use std::io::{self, Stdout};

use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};

use crate::{app::App, terminal::Viewport};

pub struct Tui {
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl Tui {
    pub fn enter() -> io::Result<Self> {
        enable_raw_mode()?;

        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;

        let backend = CrosstermBackend::new(stdout);
        let mut terminal = match Terminal::new(backend) {
            Ok(terminal) => terminal,
            Err(error) => {
                let _ = restore_terminal();
                return Err(error);
            }
        };

        if let Err(error) = terminal.clear() {
            let _ = restore_terminal();
            return Err(error);
        }

        Ok(Self { terminal })
    }

    pub fn draw(&mut self, app: &App) -> io::Result<()> {
        self.terminal.draw(|frame| layout::draw(frame, app))?;
        Ok(())
    }

    pub fn viewport(&self) -> io::Result<Viewport> {
        let (columns, rows) = crossterm::terminal::size()?;
        Ok(Viewport::new(columns, rows))
    }
}

impl Drop for Tui {
    fn drop(&mut self) {
        let _ = self.terminal.show_cursor();
        let _ = restore_terminal();
    }
}

pub fn restore_terminal() -> io::Result<()> {
    disable_raw_mode()?;

    let mut stdout = io::stdout();
    execute!(stdout, LeaveAlternateScreen, DisableMouseCapture)?;

    Ok(())
}
