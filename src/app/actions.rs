use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use super::Modal;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Noop,
    Quit,
    Tick,
    Resize(u16, u16),
    OpenHelp,
    ToggleProfileSidebar,
    OpenCommandPalette,
    OpenSessionSwitcher,
    OpenDiagnostics,
    OpenSshImportPreview,
    OpenSearch,
    CreateProfile,
    OpenForwardingPanel,
    CreateForwardRule,
    ToggleSelectedForwardSession,
    EditSelectedProfile,
    EditSelectedHostProfile,
    AskDeleteSelectedProfile,
    AskDeleteSelectedHostProfile,
    ConfirmDeleteSelectedProfile,
    ConfirmDeleteSelectedForward,
    ConfirmQuit,
    SubmitModal,
    CancelModal,
    InputChar(char),
    InputBackspace,
    NextField,
    PreviousField,
    ToggleFormValue,
    ClearSearch,
    ReconnectActiveSession,
    CancelReconnect,
    CloseActiveSession,
    ScrollTerminalUp,
    ScrollTerminalDown,
    MoveSelectionUp,
    MoveSelectionDown,
    FocusNext,
    FocusPrevious,
    OpenSelected,
}

pub fn action_from_key(key: KeyEvent, modal: Option<&Modal>) -> Action {
    if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
        return Action::Noop;
    }

    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return match key.code {
            KeyCode::Char('b') | KeyCode::Char('B') if modal.is_none() => {
                Action::ToggleProfileSidebar
            }
            KeyCode::Char('c') | KeyCode::Char('C') => Action::Quit,
            KeyCode::Char('w') | KeyCode::Char('W') => Action::CloseActiveSession,
            KeyCode::Char('s') | KeyCode::Char('S')
                if matches!(modal, Some(Modal::ProfileForm | Modal::ForwardForm)) =>
            {
                Action::SubmitModal
            }
            _ => Action::Noop,
        };
    }

    if let Some(modal) = modal {
        return action_from_modal_key(key, modal);
    }

    if key.modifiers.contains(KeyModifiers::ALT) {
        return match key.code {
            KeyCode::Char('o') | KeyCode::Char('O') => Action::OpenSessionSwitcher,
            KeyCode::Char('e') | KeyCode::Char('E') => Action::EditSelectedHostProfile,
            KeyCode::Char('d') | KeyCode::Char('D') => Action::AskDeleteSelectedHostProfile,
            _ => Action::Noop,
        };
    }

    match key.code {
        KeyCode::Char('q') => Action::Quit,
        KeyCode::Char('?') | KeyCode::F(1) => Action::OpenHelp,
        KeyCode::Char(':') => Action::OpenCommandPalette,
        KeyCode::Char('o') => Action::OpenSessionSwitcher,
        KeyCode::Char('x') => Action::OpenDiagnostics,
        KeyCode::Char('i') => Action::OpenSshImportPreview,
        KeyCode::Char('/') => Action::OpenSearch,
        KeyCode::Char('f') => Action::OpenForwardingPanel,
        KeyCode::Char('n') => Action::CreateProfile,
        KeyCode::Char('a') => Action::CreateForwardRule,
        KeyCode::Char('e') => Action::EditSelectedProfile,
        KeyCode::Char('E') => Action::EditSelectedHostProfile,
        KeyCode::Char('d') => Action::AskDeleteSelectedProfile,
        KeyCode::Char('D') => Action::AskDeleteSelectedHostProfile,
        KeyCode::Char('s') => Action::ToggleSelectedForwardSession,
        KeyCode::Char('u') => Action::ClearSearch,
        KeyCode::Char('r') => Action::ReconnectActiveSession,
        KeyCode::Esc => Action::CancelReconnect,
        KeyCode::Up | KeyCode::Char('k') => Action::MoveSelectionUp,
        KeyCode::Down | KeyCode::Char('j') => Action::MoveSelectionDown,
        KeyCode::Tab => Action::FocusNext,
        KeyCode::BackTab => Action::FocusPrevious,
        KeyCode::Enter => Action::OpenSelected,
        _ => Action::Noop,
    }
}

fn action_from_modal_key(key: KeyEvent, modal: &Modal) -> Action {
    match modal {
        Modal::Help => match key.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('?') => Action::CancelModal,
            _ => Action::Noop,
        },
        Modal::CommandPalette => match key.code {
            KeyCode::Esc => Action::CancelModal,
            KeyCode::Enter => Action::SubmitModal,
            KeyCode::Backspace => Action::InputBackspace,
            KeyCode::Down | KeyCode::Tab => Action::NextField,
            KeyCode::Up | KeyCode::BackTab => Action::PreviousField,
            KeyCode::Char(character) => Action::InputChar(character),
            _ => Action::Noop,
        },
        Modal::SessionSwitcher => match key.code {
            KeyCode::Esc | KeyCode::Char('q') => Action::CancelModal,
            KeyCode::Enter => Action::SubmitModal,
            KeyCode::Down | KeyCode::Tab | KeyCode::Char('j') => Action::NextField,
            KeyCode::Up | KeyCode::BackTab | KeyCode::Char('k') => Action::PreviousField,
            _ => Action::Noop,
        },
        Modal::Diagnostics => match key.code {
            KeyCode::Esc | KeyCode::Char('q') => Action::CancelModal,
            _ => Action::Noop,
        },
        Modal::Search => match key.code {
            KeyCode::Esc => Action::CancelModal,
            KeyCode::Enter => Action::SubmitModal,
            KeyCode::Backspace => Action::InputBackspace,
            KeyCode::Char(character) => Action::InputChar(character),
            _ => Action::Noop,
        },
        Modal::ProfileForm => match key.code {
            KeyCode::Esc => Action::CancelModal,
            KeyCode::F(2) => Action::SubmitModal,
            KeyCode::Enter | KeyCode::Tab | KeyCode::Down => Action::NextField,
            KeyCode::BackTab | KeyCode::Up => Action::PreviousField,
            KeyCode::Backspace => Action::InputBackspace,
            KeyCode::Char(' ') => Action::ToggleFormValue,
            KeyCode::Char(character) => Action::InputChar(character),
            _ => Action::Noop,
        },
        Modal::ForwardForm => match key.code {
            KeyCode::Esc => Action::CancelModal,
            KeyCode::F(2) => Action::SubmitModal,
            KeyCode::Enter | KeyCode::Tab | KeyCode::Down => Action::NextField,
            KeyCode::BackTab | KeyCode::Up => Action::PreviousField,
            KeyCode::Backspace => Action::InputBackspace,
            KeyCode::Char(' ') => Action::ToggleFormValue,
            KeyCode::Char(character) => Action::InputChar(character),
            _ => Action::Noop,
        },
        Modal::ConfirmDelete => match key.code {
            KeyCode::Char('y') | KeyCode::Char('Y') => Action::ConfirmDeleteSelectedProfile,
            KeyCode::Esc | KeyCode::Char('n') | KeyCode::Char('N') => Action::CancelModal,
            _ => Action::Noop,
        },
        Modal::ConfirmDeleteForward => match key.code {
            KeyCode::Char('y') | KeyCode::Char('Y') => Action::ConfirmDeleteSelectedForward,
            KeyCode::Esc | KeyCode::Char('n') | KeyCode::Char('N') => Action::CancelModal,
            _ => Action::Noop,
        },
        Modal::ConfirmQuit => match key.code {
            KeyCode::Char('y') | KeyCode::Char('Y') => Action::ConfirmQuit,
            KeyCode::Esc | KeyCode::Char('n') | KeyCode::Char('N') => Action::CancelModal,
            _ => Action::Noop,
        },
        Modal::ImportPreview => match key.code {
            KeyCode::Enter | KeyCode::Char('i') | KeyCode::Char('I') => Action::SubmitModal,
            KeyCode::Esc | KeyCode::Char('q') => Action::CancelModal,
            _ => Action::Noop,
        },
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    use super::{Action, action_from_key};
    use crate::app::Modal;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    #[test]
    fn maps_quit_keys() {
        assert_eq!(action_from_key(key(KeyCode::Char('q')), None), Action::Quit);
        assert_eq!(
            action_from_key(
                KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
                None
            ),
            Action::Quit
        );
        assert_eq!(
            action_from_key(
                KeyEvent::new(KeyCode::Char('b'), KeyModifiers::CONTROL),
                None
            ),
            Action::ToggleProfileSidebar
        );
    }

    #[test]
    fn maps_navigation_keys() {
        assert_eq!(
            action_from_key(key(KeyCode::Char('j')), None),
            Action::MoveSelectionDown
        );
        assert_eq!(
            action_from_key(key(KeyCode::Char('k')), None),
            Action::MoveSelectionUp
        );
        assert_eq!(action_from_key(key(KeyCode::Tab), None), Action::FocusNext);
    }

    #[test]
    fn maps_profile_management_keys() {
        assert_eq!(
            action_from_key(key(KeyCode::Char('n')), None),
            Action::CreateProfile
        );
        assert_eq!(
            action_from_key(key(KeyCode::Char('e')), None),
            Action::EditSelectedProfile
        );
        assert_eq!(
            action_from_key(key(KeyCode::Char('E')), None),
            Action::EditSelectedHostProfile
        );
        assert_eq!(
            action_from_key(key(KeyCode::Char('D')), None),
            Action::AskDeleteSelectedHostProfile
        );
        assert_eq!(
            action_from_key(key(KeyCode::Char('/')), None),
            Action::OpenSearch
        );
        assert_eq!(
            action_from_key(key(KeyCode::Char(':')), None),
            Action::OpenCommandPalette
        );
        assert_eq!(
            action_from_key(key(KeyCode::Char('o')), None),
            Action::OpenSessionSwitcher
        );
        assert_eq!(
            action_from_key(KeyEvent::new(KeyCode::Char('o'), KeyModifiers::ALT), None),
            Action::OpenSessionSwitcher
        );
        assert_eq!(
            action_from_key(KeyEvent::new(KeyCode::Char('e'), KeyModifiers::ALT), None),
            Action::EditSelectedHostProfile
        );
        assert_eq!(
            action_from_key(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::ALT), None),
            Action::AskDeleteSelectedHostProfile
        );
        assert_eq!(
            action_from_key(key(KeyCode::Char('x')), None),
            Action::OpenDiagnostics
        );
        assert_eq!(
            action_from_key(key(KeyCode::Char('i')), None),
            Action::OpenSshImportPreview
        );
        assert_eq!(
            action_from_key(key(KeyCode::Char('f')), None),
            Action::OpenForwardingPanel
        );
        assert_eq!(
            action_from_key(key(KeyCode::Char('a')), None),
            Action::CreateForwardRule
        );
        assert_eq!(
            action_from_key(key(KeyCode::Char('r')), None),
            Action::ReconnectActiveSession
        );
        assert_eq!(
            action_from_key(key(KeyCode::Char('s')), None),
            Action::ToggleSelectedForwardSession
        );
        assert_eq!(
            action_from_key(key(KeyCode::Esc), None),
            Action::CancelReconnect
        );
        assert_eq!(
            action_from_key(
                KeyEvent::new(KeyCode::Char('w'), KeyModifiers::CONTROL),
                None
            ),
            Action::CloseActiveSession
        );
    }

    #[test]
    fn maps_search_text_input() {
        assert_eq!(
            action_from_key(key(KeyCode::Char('d')), Some(&Modal::Search)),
            Action::InputChar('d')
        );
        assert_eq!(
            action_from_key(key(KeyCode::Backspace), Some(&Modal::Search)),
            Action::InputBackspace
        );
        assert_eq!(
            action_from_key(key(KeyCode::Enter), Some(&Modal::Search)),
            Action::SubmitModal
        );
    }

    #[test]
    fn maps_forward_form_input() {
        assert_eq!(
            action_from_key(key(KeyCode::Char('d')), Some(&Modal::ForwardForm)),
            Action::InputChar('d')
        );
        assert_eq!(
            action_from_key(key(KeyCode::Char(' ')), Some(&Modal::ForwardForm)),
            Action::ToggleFormValue
        );
        assert_eq!(
            action_from_key(key(KeyCode::F(2)), Some(&Modal::ForwardForm)),
            Action::SubmitModal
        );
    }

    #[test]
    fn maps_forward_delete_confirmation() {
        assert_eq!(
            action_from_key(key(KeyCode::Char('y')), Some(&Modal::ConfirmDeleteForward)),
            Action::ConfirmDeleteSelectedForward
        );
    }

    #[test]
    fn maps_phase_six_modals() {
        assert_eq!(
            action_from_key(key(KeyCode::Enter), Some(&Modal::CommandPalette)),
            Action::SubmitModal
        );
        assert_eq!(
            action_from_key(key(KeyCode::Down), Some(&Modal::CommandPalette)),
            Action::NextField
        );
        assert_eq!(
            action_from_key(key(KeyCode::Enter), Some(&Modal::SessionSwitcher)),
            Action::SubmitModal
        );
        assert_eq!(
            action_from_key(key(KeyCode::Char('j')), Some(&Modal::SessionSwitcher)),
            Action::NextField
        );
        assert_eq!(
            action_from_key(key(KeyCode::Char('q')), Some(&Modal::Diagnostics)),
            Action::CancelModal
        );
        assert_eq!(
            action_from_key(key(KeyCode::Char('y')), Some(&Modal::ConfirmQuit)),
            Action::ConfirmQuit
        );
        assert_eq!(
            action_from_key(key(KeyCode::Char('i')), Some(&Modal::ImportPreview)),
            Action::SubmitModal
        );
    }
}
