//! Official keyboard mappings for Scientific mode.
//!
//! Trig letters S/O/T/U/I/J select sin/cos/tan/sec/csc/cot. Shift selects the
//! inverse, Ctrl selects the hyperbolic variant and Ctrl+Shift selects the
//! inverse hyperbolic variant. `action_for_scientific_char` handles digits,
//! operators, delimiters and constants; this module owns letters, symbol
//! extras and the F3/F4/F5 angle-unit keys.
//!
//! Escape closes an open menu before it clears the calculator.

use super::super::calculator::Action;
use super::super::keymap::Key;
use super::{AngleUnit, ScientificAction};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScientificChord {
    pub shift: bool,
    pub ctrl: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScientificKey {
    Base(Action),
    Extra(ScientificAction),
}

fn letter_action(letter: char, shift: bool) -> Option<ScientificKey> {
    let action = match (letter, shift) {
        ('s', false) => ScientificKey::Base(Action::Sin),
        ('s', true) => ScientificKey::Extra(ScientificAction::Asin),
        ('o', false) => ScientificKey::Base(Action::Cos),
        ('o', true) => ScientificKey::Extra(ScientificAction::Acos),
        ('t', false) => ScientificKey::Base(Action::Tan),
        ('t', true) => ScientificKey::Extra(ScientificAction::Atan),
        ('u', false) => ScientificKey::Extra(ScientificAction::Sec),
        ('u', true) => ScientificKey::Extra(ScientificAction::Asec),
        ('i', false) => ScientificKey::Extra(ScientificAction::Csc),
        ('i', true) => ScientificKey::Extra(ScientificAction::Acsc),
        ('j', false) => ScientificKey::Extra(ScientificAction::Cot),
        ('j', true) => ScientificKey::Extra(ScientificAction::Acot),
        ('l', false) => ScientificKey::Base(Action::Log),
        ('l', true) => ScientificKey::Extra(ScientificAction::LogBase),
        ('n', _) => ScientificKey::Base(Action::Ln),
        ('p', _) => ScientificKey::Base(Action::Pi),
        ('e', _) => ScientificKey::Base(Action::Euler),
        ('m', _) => ScientificKey::Extra(ScientificAction::Dms),
        ('v', _) => ScientificKey::Extra(ScientificAction::Fe),
        ('x', _) => ScientificKey::Base(Action::Exp),
        ('y', _) => ScientificKey::Base(Action::Power),
        ('q', _) => ScientificKey::Base(Action::Square),
        ('r', _) => ScientificKey::Base(Action::Reciprocal),
        ('d', _) => ScientificKey::Base(Action::Modulo),
        ('g', _) => ScientificKey::Extra(ScientificAction::TwoPow),
        ('b', _) => ScientificKey::Extra(ScientificAction::Cbrt),
        _ => return None,
    };
    Some(action)
}

fn ctrl_action(letter: char, shift: bool) -> Option<ScientificKey> {
    let action = match (letter, shift) {
        ('s', false) => ScientificKey::Extra(ScientificAction::Sinh),
        ('s', true) => ScientificKey::Extra(ScientificAction::Asinh),
        ('o', false) => ScientificKey::Extra(ScientificAction::Cosh),
        ('o', true) => ScientificKey::Extra(ScientificAction::Acosh),
        ('t', false) => ScientificKey::Extra(ScientificAction::Tanh),
        ('t', true) => ScientificKey::Extra(ScientificAction::Atanh),
        ('u', false) => ScientificKey::Extra(ScientificAction::Sech),
        ('u', true) => ScientificKey::Extra(ScientificAction::Asech),
        ('i', false) => ScientificKey::Extra(ScientificAction::Csch),
        ('i', true) => ScientificKey::Extra(ScientificAction::Acsch),
        ('j', false) => ScientificKey::Extra(ScientificAction::Coth),
        ('j', true) => ScientificKey::Extra(ScientificAction::Acoth),
        ('n', false) => ScientificKey::Base(Action::Exp),
        ('y', false) => ScientificKey::Extra(ScientificAction::YRoot),
        ('g', false) => ScientificKey::Base(Action::TenPow),
        _ => return None,
    };
    Some(action)
}

pub fn scientific_key_for_chord(ch: char, chord: ScientificChord) -> Option<ScientificKey> {
    let letter = ch.to_ascii_lowercase();
    if chord.ctrl {
        return ctrl_action(letter, chord.shift);
    }
    match ch {
        '#' => Some(ScientificKey::Extra(ScientificAction::Cube)),
        '@' => Some(ScientificKey::Base(Action::SquareRoot)),
        '!' => Some(ScientificKey::Base(Action::Factorial)),
        '^' => Some(ScientificKey::Base(Action::Power)),
        _ => letter_action(letter, chord.shift),
    }
}

pub fn scientific_key_for_char(ch: char) -> Option<ScientificKey> {
    scientific_key_for_chord(
        ch,
        ScientificChord {
            shift: ch.is_ascii_uppercase(),
            ctrl: false,
        },
    )
}

pub fn scientific_angle_for_key(key: Key) -> Option<AngleUnit> {
    match key {
        Key::F3 => Some(AngleUnit::Degrees),
        Key::F4 => Some(AngleUnit::Radians),
        Key::F5 => Some(AngleUnit::Gradians),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::keymap::action_for_scientific_char;

    fn base(ch: char) -> Option<ScientificKey> {
        scientific_key_for_char(ch)
    }

    fn chord(ch: char, shift: bool, ctrl: bool) -> Option<ScientificKey> {
        scientific_key_for_chord(ch, ScientificChord { shift, ctrl })
    }

    #[test]
    fn trig_letters_cover_plain_shifted_and_hyperbolic_periods() {
        let trig = [
            (
                's',
                ScientificKey::Base(Action::Sin),
                ScientificAction::Asin,
                ScientificAction::Sinh,
                ScientificAction::Asinh,
            ),
            (
                'o',
                ScientificKey::Base(Action::Cos),
                ScientificAction::Acos,
                ScientificAction::Cosh,
                ScientificAction::Acosh,
            ),
            (
                't',
                ScientificKey::Base(Action::Tan),
                ScientificAction::Atan,
                ScientificAction::Tanh,
                ScientificAction::Atanh,
            ),
            (
                'u',
                ScientificKey::Extra(ScientificAction::Sec),
                ScientificAction::Asec,
                ScientificAction::Sech,
                ScientificAction::Asech,
            ),
            (
                'i',
                ScientificKey::Extra(ScientificAction::Csc),
                ScientificAction::Acsc,
                ScientificAction::Csch,
                ScientificAction::Acsch,
            ),
            (
                'j',
                ScientificKey::Extra(ScientificAction::Cot),
                ScientificAction::Acot,
                ScientificAction::Coth,
                ScientificAction::Acoth,
            ),
        ];
        for (ch, plain_key, inverse, hyperbolic, inverse_hyp) in trig {
            assert_eq!(base(ch), Some(plain_key), "{ch}");
            assert_eq!(
                chord(ch, true, false),
                Some(ScientificKey::Extra(inverse)),
                "shift+{ch}"
            );
            assert_eq!(
                chord(ch, false, true),
                Some(ScientificKey::Extra(hyperbolic)),
                "ctrl+{ch}"
            );
            assert_eq!(
                chord(ch, true, true),
                Some(ScientificKey::Extra(inverse_hyp)),
                "ctrl+shift+{ch}"
            );
            assert_eq!(
                base(ch.to_ascii_uppercase()),
                Some(ScientificKey::Extra(inverse)),
                "Shift+{ch}"
            );
        }
    }

    #[test]
    fn non_trig_letters_and_symbols_match_official_shortcuts() {
        let plain = [
            ('l', ScientificKey::Base(Action::Log)),
            ('n', ScientificKey::Base(Action::Ln)),
            ('p', ScientificKey::Base(Action::Pi)),
            ('e', ScientificKey::Base(Action::Euler)),
            ('m', ScientificKey::Extra(ScientificAction::Dms)),
            ('v', ScientificKey::Extra(ScientificAction::Fe)),
            ('x', ScientificKey::Base(Action::Exp)),
            ('y', ScientificKey::Base(Action::Power)),
            ('q', ScientificKey::Base(Action::Square)),
            ('@', ScientificKey::Base(Action::SquareRoot)),
            ('r', ScientificKey::Base(Action::Reciprocal)),
            ('d', ScientificKey::Base(Action::Modulo)),
            ('g', ScientificKey::Extra(ScientificAction::TwoPow)),
            ('!', ScientificKey::Base(Action::Factorial)),
            ('#', ScientificKey::Extra(ScientificAction::Cube)),
            ('b', ScientificKey::Extra(ScientificAction::Cbrt)),
            ('^', ScientificKey::Base(Action::Power)),
        ];
        for (ch, key) in plain {
            assert_eq!(base(ch), Some(key), "{ch}");
        }
        assert_eq!(
            base('L'),
            Some(ScientificKey::Extra(ScientificAction::LogBase))
        );
        assert_eq!(base('E'), Some(ScientificKey::Base(Action::Euler)));
        assert_eq!(
            chord('n', false, true),
            Some(ScientificKey::Base(Action::Exp))
        );
        assert_eq!(
            chord('y', false, true),
            Some(ScientificKey::Extra(ScientificAction::YRoot))
        );
        assert_eq!(
            chord('g', false, true),
            Some(ScientificKey::Base(Action::TenPow))
        );
    }

    #[test]
    fn legacy_invented_letters_no_longer_map() {
        for ch in ['h', 'f', 'k', 'w', 'a', 'z', 'c'] {
            assert_eq!(base(ch), None, "{ch}");
            assert_eq!(action_for_scientific_char(ch), None, "{ch}");
        }
        for ch in ['H', 'F', 'K', 'W', 'A', 'Z', 'C'] {
            assert_eq!(base(ch), None, "{ch}");
            assert_eq!(action_for_scientific_char(ch), None, "{ch}");
        }
        assert_eq!(base('i'), Some(ScientificKey::Extra(ScientificAction::Csc)));
        assert_eq!(base('u'), Some(ScientificKey::Extra(ScientificAction::Sec)));
        assert_eq!(base('j'), Some(ScientificKey::Extra(ScientificAction::Cot)));
        assert_eq!(base('o'), Some(ScientificKey::Base(Action::Cos)));
        assert_eq!(base('d'), Some(ScientificKey::Base(Action::Modulo)));
        assert_eq!(base('m'), Some(ScientificKey::Extra(ScientificAction::Dms)));
        assert_eq!(base('v'), Some(ScientificKey::Extra(ScientificAction::Fe)));
        assert_eq!(
            base('g'),
            Some(ScientificKey::Extra(ScientificAction::TwoPow))
        );
    }

    #[test]
    fn angle_unit_function_keys_are_scientific_only() {
        assert_eq!(scientific_angle_for_key(Key::F3), Some(AngleUnit::Degrees));
        assert_eq!(scientific_angle_for_key(Key::F4), Some(AngleUnit::Radians));
        assert_eq!(scientific_angle_for_key(Key::F5), Some(AngleUnit::Gradians));
        assert_eq!(scientific_angle_for_key(Key::F9), None);
    }
}
