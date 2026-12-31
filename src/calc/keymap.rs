use super::calculator::Action;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Backspace,
    Delete,
    Escape,
    Enter,
    F3,
    F4,
    F5,
    F9,
}

pub fn action_for_char(ch: char) -> Option<Action> {
    match ch {
        '0'..='9' => Some(Action::Digit(ch as u8 - b'0')),
        '.' | ',' => Some(Action::Decimal),
        '+' => Some(Action::Add),
        '-' => Some(Action::Subtract),
        '*' => Some(Action::Multiply),
        '/' => Some(Action::Divide),
        '%' => Some(Action::Percent),
        '=' => Some(Action::Equals),
        'r' | 'R' => Some(Action::Reciprocal),
        '@' => Some(Action::SquareRoot),
        'q' | 'Q' => Some(Action::Square),
        'x' | 'X' => Some(Action::Exp),
        'y' | 'Y' => Some(Action::Power),
        _ => None,
    }
}

pub fn action_for_key(key: Key) -> Option<Action> {
    match key {
        Key::Backspace => Some(Action::Backspace),
        Key::Delete => Some(Action::ClearEntry),
        Key::Escape => Some(Action::Clear),
        Key::Enter => Some(Action::Equals),
        Key::F3 | Key::F4 | Key::F5 => None,
        Key::F9 => Some(Action::ToggleSign),
    }
}

pub fn action_for_ctrl_char(ch: char) -> Option<Action> {
    match ch.to_ascii_lowercase() {
        'm' => Some(Action::MemoryStore),
        'r' => Some(Action::MemoryRecall),
        'l' => Some(Action::MemoryClear),
        'p' => Some(Action::MemoryAdd),
        'q' => Some(Action::MemorySubtract),
        _ => None,
    }
}

pub fn action_for_scientific_char(ch: char) -> Option<Action> {
    match ch {
        '%' => Some(Action::Modulo),
        '^' => Some(Action::Power),
        '!' => Some(Action::Factorial),
        '(' => Some(Action::OpenParen),
        ')' => Some(Action::CloseParen),
        'p' | 'P' => Some(Action::Pi),
        'e' | 'E' => Some(Action::Euler),
        _ => action_for_char(ch),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::calculator::Action;

    #[test]
    fn maps_digit_characters() {
        for digit in 0u8..=9 {
            let ch = char::from(b'0' + digit);
            assert_eq!(action_for_char(ch), Some(Action::Digit(digit)));
        }
    }

    #[test]
    fn maps_operator_and_equals_characters() {
        assert_eq!(action_for_char('.'), Some(Action::Decimal));
        assert_eq!(action_for_char(','), Some(Action::Decimal));
        assert_eq!(action_for_char('+'), Some(Action::Add));
        assert_eq!(action_for_char('-'), Some(Action::Subtract));
        assert_eq!(action_for_char('*'), Some(Action::Multiply));
        assert_eq!(action_for_char('/'), Some(Action::Divide));
        assert_eq!(action_for_char('%'), Some(Action::Percent));
        assert_eq!(action_for_char('='), Some(Action::Equals));
    }

    #[test]
    fn maps_function_characters() {
        for ch in ['r', 'R'] {
            assert_eq!(action_for_char(ch), Some(Action::Reciprocal));
        }
        assert_eq!(action_for_char('@'), Some(Action::SquareRoot));
        for ch in ['q', 'Q'] {
            assert_eq!(action_for_char(ch), Some(Action::Square));
        }
        for ch in ['x', 'X'] {
            assert_eq!(action_for_char(ch), Some(Action::Exp));
        }
        for ch in ['y', 'Y'] {
            assert_eq!(action_for_char(ch), Some(Action::Power));
        }
    }

    #[test]
    fn unknown_characters_have_no_action() {
        for ch in [
            'a', 'A', 'e', 'c', 'C', 's', 'S', '!', ';', ' ', '\n', '(', '中',
        ] {
            assert_eq!(action_for_char(ch), None);
        }
    }

    #[test]
    fn maps_special_keys() {
        assert_eq!(action_for_key(Key::Backspace), Some(Action::Backspace));
        assert_eq!(action_for_key(Key::Delete), Some(Action::ClearEntry));
        assert_eq!(action_for_key(Key::Escape), Some(Action::Clear));
        assert_eq!(action_for_key(Key::Enter), Some(Action::Equals));
        assert_eq!(action_for_key(Key::F9), Some(Action::ToggleSign));
        for key in [Key::F3, Key::F4, Key::F5] {
            assert_eq!(action_for_key(key), None, "{key:?}");
        }
    }

    #[test]
    fn maps_scientific_symbols_constants_and_base_fallback() {
        assert_eq!(action_for_scientific_char('%'), Some(Action::Modulo));
        assert_eq!(action_for_char('%'), Some(Action::Percent));
        assert_eq!(action_for_scientific_char('^'), Some(Action::Power));
        assert_eq!(action_for_scientific_char('!'), Some(Action::Factorial));
        assert_eq!(action_for_scientific_char('('), Some(Action::OpenParen));
        assert_eq!(action_for_scientific_char(')'), Some(Action::CloseParen));
        for ch in ['p', 'P'] {
            assert_eq!(action_for_scientific_char(ch), Some(Action::Pi));
        }
        for ch in ['e', 'E'] {
            assert_eq!(action_for_scientific_char(ch), Some(Action::Euler));
        }
        assert_eq!(action_for_scientific_char('5'), Some(Action::Digit(5)));
        assert_eq!(action_for_scientific_char('+'), Some(Action::Add));
        assert_eq!(action_for_scientific_char('r'), Some(Action::Reciprocal));
        assert_eq!(action_for_scientific_char('q'), Some(Action::Square));
        assert_eq!(action_for_scientific_char('x'), Some(Action::Exp));
        assert_eq!(action_for_scientific_char('y'), Some(Action::Power));
        assert_eq!(action_for_scientific_char('@'), Some(Action::SquareRoot));
        for ch in ['s', 'c', 't', 'l', 'n', 'h', 'f', 'k', 'w', 'a', 'z'] {
            assert_eq!(action_for_scientific_char(ch), None, "{ch}");
            assert_eq!(
                action_for_scientific_char(ch.to_ascii_uppercase()),
                None,
                "{ch}"
            );
        }
        assert_eq!(action_for_scientific_char(' '), None);
    }

    #[test]
    fn maps_memory_control_shortcuts() {
        for ch in ['m', 'M'] {
            assert_eq!(action_for_ctrl_char(ch), Some(Action::MemoryStore));
        }
        for ch in ['r', 'R'] {
            assert_eq!(action_for_ctrl_char(ch), Some(Action::MemoryRecall));
        }
        for ch in ['l', 'L'] {
            assert_eq!(action_for_ctrl_char(ch), Some(Action::MemoryClear));
        }
        for ch in ['p', 'P'] {
            assert_eq!(action_for_ctrl_char(ch), Some(Action::MemoryAdd));
        }
        for ch in ['q', 'Q'] {
            assert_eq!(action_for_ctrl_char(ch), Some(Action::MemorySubtract));
        }
        for ch in ['x', 'X', '1', '+', ' '] {
            assert_eq!(action_for_ctrl_char(ch), None);
        }
        assert_eq!(action_for_char('r'), Some(Action::Reciprocal));
        assert_eq!(action_for_char('q'), Some(Action::Square));
        assert_eq!(action_for_char('m'), None);
    }
}
