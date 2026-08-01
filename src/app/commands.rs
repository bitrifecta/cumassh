#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandPaletteCommand {
    Help,
    ToggleProfileSidebar,
    SearchProfiles,
    CreateProfile,
    SwitchSession,
    ForwardingPanel,
    Diagnostics,
    ImportSshConfig,
    Quit,
}

impl CommandPaletteCommand {
    pub fn label(self) -> &'static str {
        match self {
            Self::Help => "Open help",
            Self::ToggleProfileSidebar => "Toggle profile sidebar",
            Self::SearchProfiles => "Search profiles",
            Self::CreateProfile => "Create profile",
            Self::SwitchSession => "Switch session",
            Self::ForwardingPanel => "Open forwarding panel",
            Self::Diagnostics => "Open diagnostics",
            Self::ImportSshConfig => "Import ~/.ssh/config",
            Self::Quit => "Quit CumaSSH",
        }
    }

    pub fn keywords(self) -> &'static str {
        match self {
            Self::Help => "help keyboard shortcuts",
            Self::ToggleProfileSidebar => "toggle hide show profile sidebar hosts",
            Self::SearchProfiles => "search filter profiles hosts",
            Self::CreateProfile => "new create profile host",
            Self::SwitchSession => "switch session terminal tab picker open",
            Self::ForwardingPanel => "forwarding forwards tunnel port",
            Self::Diagnostics => "diagnostics status logs backend errors",
            Self::ImportSshConfig => "import ssh config openssh",
            Self::Quit => "quit exit close",
        }
    }
}

const COMMANDS: [CommandPaletteCommand; 9] = [
    CommandPaletteCommand::Help,
    CommandPaletteCommand::ToggleProfileSidebar,
    CommandPaletteCommand::SearchProfiles,
    CommandPaletteCommand::CreateProfile,
    CommandPaletteCommand::SwitchSession,
    CommandPaletteCommand::ForwardingPanel,
    CommandPaletteCommand::Diagnostics,
    CommandPaletteCommand::ImportSshConfig,
    CommandPaletteCommand::Quit,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandPaletteItem {
    command: CommandPaletteCommand,
    label: &'static str,
}

impl CommandPaletteItem {
    fn new(command: CommandPaletteCommand) -> Self {
        Self {
            command,
            label: command.label(),
        }
    }

    pub fn command(&self) -> CommandPaletteCommand {
        self.command
    }

    pub fn label(&self) -> &'static str {
        self.label
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandPaletteState {
    query: String,
    selected: usize,
}

impl CommandPaletteState {
    pub fn new() -> Self {
        Self {
            query: String::new(),
            selected: 0,
        }
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn selected_index(&self) -> Option<usize> {
        (!self.filtered_commands().is_empty()).then_some(self.selected)
    }

    pub fn filtered_commands(&self) -> Vec<CommandPaletteItem> {
        let query = self.query.trim().to_ascii_lowercase();

        COMMANDS
            .iter()
            .copied()
            .filter(|command| {
                query.is_empty()
                    || command.label().to_ascii_lowercase().contains(&query)
                    || command.keywords().contains(&query)
            })
            .map(CommandPaletteItem::new)
            .collect()
    }

    pub fn selected_command(&self) -> Option<CommandPaletteCommand> {
        self.filtered_commands()
            .get(self.selected)
            .map(CommandPaletteItem::command)
    }

    pub fn push_character(&mut self, character: char) {
        if !character.is_control() {
            self.query.push(character);
            self.clamp_selection();
        }
    }

    pub fn backspace(&mut self) {
        self.query.pop();
        self.clamp_selection();
    }

    pub fn next(&mut self) {
        let count = self.filtered_commands().len();

        if count == 0 {
            self.selected = 0;
            return;
        }

        self.selected = self.selected.saturating_add(1).min(count - 1);
    }

    pub fn previous(&mut self) {
        self.selected = self.selected.saturating_sub(1);
    }

    fn clamp_selection(&mut self) {
        let count = self.filtered_commands().len();

        if count == 0 {
            self.selected = 0;
        } else {
            self.selected = self.selected.min(count - 1);
        }
    }
}

impl Default for CommandPaletteState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::{CommandPaletteCommand, CommandPaletteState};

    #[test]
    fn filters_commands_by_query() {
        let mut state = CommandPaletteState::new();

        for character in "diag".chars() {
            state.push_character(character);
        }

        assert_eq!(state.filtered_commands().len(), 1);
        assert_eq!(
            state.selected_command(),
            Some(CommandPaletteCommand::Diagnostics)
        );
    }
}
