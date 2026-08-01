pub mod input;
pub mod pty;
pub mod screen;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Viewport {
    columns: u16,
    rows: u16,
}

impl Viewport {
    pub fn new(columns: u16, rows: u16) -> Self {
        Self { columns, rows }
    }

    pub fn columns(self) -> u16 {
        self.columns
    }

    pub fn rows(self) -> u16 {
        self.rows
    }

    pub fn clamp_minimum(self) -> Self {
        Self {
            columns: self.columns.max(1),
            rows: self.rows.max(1),
        }
    }
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            columns: 80,
            rows: 24,
        }
    }
}
