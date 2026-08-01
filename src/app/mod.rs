pub mod actions;
#[cfg(test)]
mod app_tests;
pub mod commands;
pub mod events;
pub mod forwarding;
mod forwarding_form;
mod forwarding_toggle;
mod forwarding_view;
mod lifecycle;
mod modal_control;
mod profile_form;
mod profiles;
mod session_control;
mod session_input;
mod session_state;
mod session_switcher;
pub mod sessions;
mod sidebar;
mod view;

#[cfg(test)]
mod forwarding_tests;
#[cfg(test)]
mod profile_action_tests;
#[cfg(test)]
mod session_reuse_tests;
#[cfg(test)]
mod sessions_tests;
#[cfg(test)]
mod sidebar_tests;

use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use uuid::Uuid;

use crate::{
    config::{
        ConfigError, ConfigStatus, ConfigStore, SshConfigImportPreview, model::CumaSshConfig,
    },
    logging::DiagnosticsBuffer,
    ssh::{BackendStatus, OpenSshBackend, SessionEvent},
    terminal::Viewport,
};

use actions::{Action, action_from_key};
use commands::CommandPaletteState;
use events::{AppEvent, MouseScrollDirection};
use forwarding::ForwardSelection;
use forwarding_form::ForwardFormState;
use profile_form::ProfileFormState;
use session_switcher::SessionSwitcherState;
use sessions::Session;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusArea {
    Hosts,
    Forwarding,
    Sessions,
    Status,
}

impl FocusArea {
    pub fn label(self) -> &'static str {
        match self {
            Self::Hosts => "hosts",
            Self::Forwarding => "forwarding",
            Self::Sessions => "sessions",
            Self::Status => "status",
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Hosts => Self::Forwarding,
            Self::Forwarding => Self::Sessions,
            Self::Sessions => Self::Status,
            Self::Status => Self::Hosts,
        }
    }

    fn previous(self) -> Self {
        match self {
            Self::Hosts => Self::Status,
            Self::Forwarding => Self::Hosts,
            Self::Sessions => Self::Forwarding,
            Self::Status => Self::Sessions,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modal {
    Help,
    CommandPalette,
    SessionSwitcher,
    Diagnostics,
    Search,
    ProfileForm,
    ForwardForm,
    ConfirmDelete,
    ConfirmDeleteForward,
    ConfirmQuit,
    ImportPreview,
}

#[derive(Debug)]
pub struct App {
    should_quit: bool,
    focus: FocusArea,
    modal: Option<Modal>,
    config: CumaSshConfig,
    store: ConfigStore,
    config_status: ConfigStatus,
    visible_profiles: Vec<usize>,
    selected_profile: Option<usize>,
    profile_sidebar_visible: bool,
    search_query: String,
    form: Option<ProfileFormState>,
    forward_form: Option<ForwardFormState>,
    command_palette: Option<CommandPaletteState>,
    session_switcher: Option<SessionSwitcherState>,
    import_preview: Option<SshConfigImportPreview>,
    delete_target: Option<Uuid>,
    delete_forward_target: Option<ForwardSelection>,
    selected_forward: Option<usize>,
    sessions: Vec<Session>,
    active_session: Option<usize>,
    session_key_prefix: bool,
    ssh_backend: OpenSshBackend,
    status_message: String,
    diagnostics: DiagnosticsBuffer,
    tick_count: u64,
    viewport: Viewport,
    backend_status: BackendStatus,
}

impl App {
    pub fn load(session_events: UnboundedSender<SessionEvent>) -> Result<Self, ConfigError> {
        let store = ConfigStore::default();
        let outcome = store.load_or_create()?;

        Ok(Self::from_loaded_config(
            store,
            outcome.config,
            outcome.status,
            session_events,
        ))
    }

    pub fn new() -> Self {
        let (session_events, _unused_receiver) = unbounded_channel();
        let store = ConfigStore::default();
        let status = ConfigStatus::not_loaded(store.path().to_path_buf());

        Self::from_loaded_config(store, CumaSshConfig::default(), status, session_events)
    }

    fn from_loaded_config(
        store: ConfigStore,
        config: CumaSshConfig,
        config_status: ConfigStatus,
        session_events: UnboundedSender<SessionEvent>,
    ) -> Self {
        let mut app = Self {
            should_quit: false,
            focus: FocusArea::Hosts,
            modal: None,
            config,
            store,
            config_status,
            visible_profiles: Vec::new(),
            selected_profile: None,
            profile_sidebar_visible: true,
            search_query: String::new(),
            form: None,
            forward_form: None,
            command_palette: None,
            session_switcher: None,
            import_preview: None,
            delete_target: None,
            delete_forward_target: None,
            selected_forward: None,
            sessions: Vec::new(),
            active_session: None,
            session_key_prefix: false,
            ssh_backend: OpenSshBackend::new(session_events),
            status_message: "ready".to_string(),
            diagnostics: DiagnosticsBuffer::default(),
            tick_count: 0,
            viewport: Viewport::default(),
            backend_status: BackendStatus::openssh_pty(),
        };

        app.refresh_visible_profiles();
        app.record_diagnostic("app", "ready");
        app
    }

    pub fn handle_event(&mut self, event: AppEvent) {
        if let AppEvent::Key(key) = &event
            && self.should_route_key_to_active_session(*key)
        {
            self.handle_session_key(*key);
            return;
        }

        let action = match event {
            AppEvent::Key(key) => action_from_key(key, self.modal.as_ref()),
            AppEvent::Resize(columns, rows) => Action::Resize(columns, rows),
            AppEvent::MouseScroll(direction) if self.modal.is_none() => match direction {
                MouseScrollDirection::Up => Action::ScrollTerminalUp,
                MouseScrollDirection::Down => Action::ScrollTerminalDown,
            },
            AppEvent::MouseScroll(_) => Action::Noop,
            AppEvent::Session(event) => {
                self.handle_session_event(event);
                return;
            }
            AppEvent::Tick => Action::Tick,
            AppEvent::Ignored => Action::Noop,
        };

        self.dispatch(action);
    }

    pub fn dispatch(&mut self, action: Action) {
        match action {
            Action::Noop => {}
            Action::Quit => self.request_quit(),
            Action::ConfirmQuit => self.confirm_quit(),
            Action::Tick => self.handle_tick(),
            Action::Resize(columns, rows) => {
                self.resize(Viewport::new(columns, rows));
                self.status_message = format!("terminal resized to {columns}x{rows}");
            }
            Action::OpenHelp => {
                self.modal = Some(Modal::Help);
                self.status_message = "help open".to_string();
            }
            Action::ToggleProfileSidebar => self.toggle_profile_sidebar(),
            Action::OpenCommandPalette => self.open_command_palette(),
            Action::OpenSessionSwitcher => self.open_session_switcher(),
            Action::OpenDiagnostics => self.open_diagnostics(),
            Action::OpenSshImportPreview => self.open_ssh_import_preview(),
            Action::OpenSearch => self.open_search(),
            Action::CreateProfile => self.open_create_profile_form(),
            Action::OpenForwardingPanel => self.open_forwarding_panel(),
            Action::CreateForwardRule => self.open_create_forward_form(),
            Action::ToggleSelectedForwardSession => self.toggle_selected_forward_session(),
            Action::EditSelectedProfile => {
                if self.focus == FocusArea::Forwarding {
                    self.open_edit_forward_form();
                } else {
                    self.open_edit_profile_form();
                }
            }
            Action::EditSelectedHostProfile => self.open_edit_profile_form(),
            Action::AskDeleteSelectedProfile => {
                if self.focus == FocusArea::Forwarding {
                    self.ask_delete_selected_forward();
                } else {
                    self.ask_delete_selected_profile();
                }
            }
            Action::AskDeleteSelectedHostProfile => self.ask_delete_selected_profile(),
            Action::ConfirmDeleteSelectedProfile => self.delete_selected_profile(),
            Action::ConfirmDeleteSelectedForward => self.delete_selected_forward(),
            Action::SubmitModal => self.submit_modal(),
            Action::CancelModal => self.cancel_modal(),
            Action::InputChar(character) => self.input_character(character),
            Action::InputBackspace => self.input_backspace(),
            Action::NextField => self.next_form_field(),
            Action::PreviousField => self.previous_form_field(),
            Action::ToggleFormValue => self.toggle_form_value(),
            Action::ClearSearch => self.clear_search(),
            Action::ReconnectActiveSession => self.reconnect_active_session(),
            Action::CancelReconnect => self.cancel_active_reconnect(),
            Action::CloseActiveSession => self.close_active_session(),
            Action::ScrollTerminalUp => self.scroll_active_terminal(self.mouse_scroll_rows()),
            Action::ScrollTerminalDown => self.scroll_active_terminal(-self.mouse_scroll_rows()),
            Action::MoveSelectionUp => {
                if self.focus == FocusArea::Forwarding {
                    self.move_selected_forward(-1);
                } else {
                    self.move_selected_profile(-1);
                }
            }
            Action::MoveSelectionDown => {
                if self.focus == FocusArea::Forwarding {
                    self.move_selected_forward(1);
                } else {
                    self.move_selected_profile(1);
                }
            }
            Action::FocusNext => {
                self.move_focus_next();
            }
            Action::FocusPrevious => {
                self.move_focus_previous();
            }
            Action::OpenSelected => {
                if self.focus == FocusArea::Forwarding {
                    self.toggle_selected_forward_session();
                } else {
                    self.open_selected_profile_session();
                }
            }
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
