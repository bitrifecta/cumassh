use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

pub fn encode_key_event(key: KeyEvent, application_cursor: bool) -> Option<Vec<u8>> {
    if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
        return None;
    }

    let mut bytes = Vec::new();

    if key.modifiers.contains(KeyModifiers::ALT) {
        bytes.push(0x1b);
    }

    if key.modifiers.contains(KeyModifiers::CONTROL)
        && let Some(control) = encode_control_key(key.code)
    {
        bytes.push(control);
        return Some(bytes);
    }

    match key.code {
        KeyCode::Char(character) => {
            let mut buffer = [0; 4];
            bytes.extend_from_slice(character.encode_utf8(&mut buffer).as_bytes());
        }
        KeyCode::Enter => bytes.push(b'\r'),
        KeyCode::Backspace => bytes.push(0x7f),
        KeyCode::Tab => bytes.push(b'\t'),
        KeyCode::BackTab => bytes.extend_from_slice(b"\x1b[Z"),
        KeyCode::Esc => bytes.push(0x1b),
        KeyCode::Up => bytes.extend_from_slice(cursor_sequence(b'A', application_cursor)),
        KeyCode::Down => bytes.extend_from_slice(cursor_sequence(b'B', application_cursor)),
        KeyCode::Right => bytes.extend_from_slice(cursor_sequence(b'C', application_cursor)),
        KeyCode::Left => bytes.extend_from_slice(cursor_sequence(b'D', application_cursor)),
        KeyCode::Home => bytes.extend_from_slice(b"\x1b[H"),
        KeyCode::End => bytes.extend_from_slice(b"\x1b[F"),
        KeyCode::PageUp => bytes.extend_from_slice(b"\x1b[5~"),
        KeyCode::PageDown => bytes.extend_from_slice(b"\x1b[6~"),
        KeyCode::Delete => bytes.extend_from_slice(b"\x1b[3~"),
        KeyCode::Insert => bytes.extend_from_slice(b"\x1b[2~"),
        KeyCode::F(number) => bytes.extend_from_slice(function_key_sequence(number)?),
        _ => return None,
    }

    Some(bytes)
}

fn encode_control_key(code: KeyCode) -> Option<u8> {
    match code {
        KeyCode::Char(character) => {
            let lower = character.to_ascii_lowercase();

            if lower.is_ascii_lowercase() {
                Some((lower as u8) - b'a' + 1)
            } else {
                match character {
                    ' ' => Some(0),
                    '[' => Some(0x1b),
                    '\\' => Some(0x1c),
                    ']' => Some(0x1d),
                    '^' => Some(0x1e),
                    '_' => Some(0x1f),
                    '?' => Some(0x7f),
                    _ => None,
                }
            }
        }
        _ => None,
    }
}

fn cursor_sequence(final_byte: u8, application_cursor: bool) -> &'static [u8] {
    match (final_byte, application_cursor) {
        (b'A', true) => b"\x1bOA",
        (b'B', true) => b"\x1bOB",
        (b'C', true) => b"\x1bOC",
        (b'D', true) => b"\x1bOD",
        (b'A', false) => b"\x1b[A",
        (b'B', false) => b"\x1b[B",
        (b'C', false) => b"\x1b[C",
        (b'D', false) => b"\x1b[D",
        _ => b"",
    }
}

fn function_key_sequence(number: u8) -> Option<&'static [u8]> {
    match number {
        1 => Some(b"\x1bOP"),
        2 => Some(b"\x1bOQ"),
        3 => Some(b"\x1bOR"),
        4 => Some(b"\x1bOS"),
        5 => Some(b"\x1b[15~"),
        6 => Some(b"\x1b[17~"),
        7 => Some(b"\x1b[18~"),
        8 => Some(b"\x1b[19~"),
        9 => Some(b"\x1b[20~"),
        10 => Some(b"\x1b[21~"),
        11 => Some(b"\x1b[23~"),
        12 => Some(b"\x1b[24~"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    use super::encode_key_event;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    #[test]
    fn encodes_printable_and_control_keys() {
        assert_eq!(
            encode_key_event(key(KeyCode::Char('a')), false),
            Some(b"a".to_vec())
        );
        assert_eq!(
            encode_key_event(
                KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
                false
            ),
            Some(vec![3])
        );
    }

    #[test]
    fn encodes_cursor_modes() {
        assert_eq!(
            encode_key_event(key(KeyCode::Up), false),
            Some(b"\x1b[A".to_vec())
        );
        assert_eq!(
            encode_key_event(key(KeyCode::Up), true),
            Some(b"\x1bOA".to_vec())
        );
    }
}
