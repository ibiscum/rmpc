use crossterm::event::{KeyCode, KeyModifiers};

use crate::config::keys::Key;

#[derive(Debug)]
pub enum InputResultEvent {
    Push,
    Pop,
    Confirm,
    NoChange,
    Cancel,
}

#[derive(Debug, Clone, Copy)]
pub enum InputEvent {
    Push(char),

    // Delete
    PopLeft,
    PopRight,
    PopWordLeft,
    PopWordRight,
    DeleteToStart,
    DeleteToEnd,

    // Movement
    Forward,
    Back,
    Start,
    End,
    ForwardWord,
    BackWord,
}

impl InputEvent {
    pub fn from_key_event(ev: Key) -> Option<Self> {
        match ev.key {
            // Movement
            KeyCode::Left if ev.modifiers.contains(KeyModifiers::CONTROL) => {
                Some(InputEvent::BackWord)
            }
            KeyCode::Right if ev.modifiers.contains(KeyModifiers::CONTROL) => {
                Some(InputEvent::ForwardWord)
            }
            KeyCode::Left => Some(InputEvent::Back),
            KeyCode::Right => Some(InputEvent::Forward),
            KeyCode::Char('b') if ev.modifiers.contains(KeyModifiers::CONTROL) => {
                Some(InputEvent::Back)
            }
            KeyCode::Char('f') if ev.modifiers.contains(KeyModifiers::CONTROL) => {
                Some(InputEvent::Forward)
            }
            KeyCode::Char('b') if ev.modifiers.contains(KeyModifiers::ALT) => {
                Some(InputEvent::BackWord)
            }
            KeyCode::Char('f') if ev.modifiers.contains(KeyModifiers::ALT) => {
                Some(InputEvent::ForwardWord)
            }
            KeyCode::Char('a') if ev.modifiers.contains(KeyModifiers::CONTROL) => {
                Some(InputEvent::Start)
            }
            KeyCode::Char('e') if ev.modifiers.contains(KeyModifiers::CONTROL) => {
                Some(InputEvent::End)
            }

            // Delete
            KeyCode::Char('h') if ev.modifiers.contains(KeyModifiers::CONTROL) => {
                Some(InputEvent::PopLeft)
            }
            KeyCode::Char('d') if ev.modifiers.contains(KeyModifiers::CONTROL) => {
                Some(InputEvent::PopRight)
            }
            KeyCode::Char('u') if ev.modifiers.contains(KeyModifiers::CONTROL) => {
                Some(InputEvent::DeleteToStart)
            }
            KeyCode::Char('k') if ev.modifiers.contains(KeyModifiers::CONTROL) => {
                Some(InputEvent::DeleteToEnd)
            }
            KeyCode::Char('w') if ev.modifiers.contains(KeyModifiers::CONTROL) => {
                Some(InputEvent::PopWordLeft)
            }
            KeyCode::Backspace if ev.modifiers.contains(KeyModifiers::ALT) => {
                Some(InputEvent::PopWordLeft)
            }
            KeyCode::Char('d') if ev.modifiers.contains(KeyModifiers::ALT) => {
                Some(InputEvent::PopWordRight)
            }
            KeyCode::Backspace => Some(InputEvent::PopLeft),

            // Other
            KeyCode::Char(c) => Some(InputEvent::Push(c)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyModifiers};

    use super::InputEvent;
    use crate::config::keys::Key;

    fn key(code: KeyCode, modifiers: KeyModifiers) -> Key {
        Key { key: code, modifiers }
    }

    #[test]
    fn maps_arrow_and_ctrl_alt_word_navigation() {
        assert!(matches!(
            InputEvent::from_key_event(key(KeyCode::Left, KeyModifiers::NONE)),
            Some(InputEvent::Back)
        ));
        assert!(matches!(
            InputEvent::from_key_event(key(KeyCode::Right, KeyModifiers::NONE)),
            Some(InputEvent::Forward)
        ));
        assert!(matches!(
            InputEvent::from_key_event(key(KeyCode::Left, KeyModifiers::CONTROL)),
            Some(InputEvent::BackWord)
        ));
        assert!(matches!(
            InputEvent::from_key_event(key(KeyCode::Right, KeyModifiers::CONTROL)),
            Some(InputEvent::ForwardWord)
        ));
        assert!(matches!(
            InputEvent::from_key_event(key(KeyCode::Char('b'), KeyModifiers::ALT)),
            Some(InputEvent::BackWord)
        ));
        assert!(matches!(
            InputEvent::from_key_event(key(KeyCode::Char('f'), KeyModifiers::ALT)),
            Some(InputEvent::ForwardWord)
        ));
    }

    #[test]
    fn maps_delete_shortcuts_and_push_fallback() {
        assert!(matches!(
            InputEvent::from_key_event(key(KeyCode::Backspace, KeyModifiers::NONE)),
            Some(InputEvent::PopLeft)
        ));
        assert!(matches!(
            InputEvent::from_key_event(key(KeyCode::Backspace, KeyModifiers::ALT)),
            Some(InputEvent::PopWordLeft)
        ));
        assert!(matches!(
            InputEvent::from_key_event(key(KeyCode::Char('d'), KeyModifiers::CONTROL)),
            Some(InputEvent::PopRight)
        ));
        assert!(matches!(
            InputEvent::from_key_event(key(KeyCode::Char('w'), KeyModifiers::CONTROL)),
            Some(InputEvent::PopWordLeft)
        ));
        assert!(matches!(
            InputEvent::from_key_event(key(KeyCode::Char('d'), KeyModifiers::ALT)),
            Some(InputEvent::PopWordRight)
        ));
        assert!(matches!(
            InputEvent::from_key_event(key(KeyCode::Char('k'), KeyModifiers::CONTROL)),
            Some(InputEvent::DeleteToEnd)
        ));
        assert!(matches!(
            InputEvent::from_key_event(key(KeyCode::Char('u'), KeyModifiers::CONTROL)),
            Some(InputEvent::DeleteToStart)
        ));
        assert!(matches!(
            InputEvent::from_key_event(key(KeyCode::Char('x'), KeyModifiers::NONE)),
            Some(InputEvent::Push('x'))
        ));
    }

    #[test]
    fn multi_modifier_inputs_follow_current_precedence() {
        assert!(matches!(
            InputEvent::from_key_event(key(KeyCode::Char('d'), KeyModifiers::CONTROL | KeyModifiers::ALT)),
            Some(InputEvent::PopRight)
        ));
        assert!(matches!(
            InputEvent::from_key_event(key(
                KeyCode::Char('b'),
                KeyModifiers::CONTROL | KeyModifiers::SHIFT
            )),
            Some(InputEvent::Back)
        ));
    }

    #[test]
    fn unmapped_keys_return_none() {
        assert!(InputEvent::from_key_event(key(KeyCode::F(1), KeyModifiers::NONE)).is_none());
        assert!(InputEvent::from_key_event(key(KeyCode::Esc, KeyModifiers::NONE)).is_none());
    }
}
