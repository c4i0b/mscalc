use super::super::calculator::Action;
use super::actions::ScientificAction;

pub const GRID_COLUMNS: usize = 5;
pub const GRID_ROWS: usize = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyKind {
    Key,
    Function,
    Operator,
    Accent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridKey {
    pub label: &'static str,
    pub action: Action,
    pub kind: KeyKind,
}

const fn key(label: &'static str, action: Action, kind: KeyKind) -> GridKey {
    GridKey {
        label,
        action,
        kind,
    }
}

pub const BUTTON_GRID: [[GridKey; GRID_COLUMNS]; GRID_ROWS] = [
    [
        key("2nd", Action::Shift, KeyKind::Function),
        key("π", Action::Pi, KeyKind::Function),
        key("e", Action::Euler, KeyKind::Function),
        key("C/CE", Action::ClearEntry, KeyKind::Function),
        key("⌫", Action::Backspace, KeyKind::Function),
    ],
    [
        key("x²", Action::Square, KeyKind::Function),
        key("1/x", Action::Reciprocal, KeyKind::Function),
        key("|x|", Action::Abs, KeyKind::Function),
        key("exp", Action::Exp, KeyKind::Function),
        key("mod", Action::Modulo, KeyKind::Function),
    ],
    [
        key("√", Action::SquareRoot, KeyKind::Function),
        key("(", Action::OpenParen, KeyKind::Function),
        key(")", Action::CloseParen, KeyKind::Function),
        key("n!", Action::Factorial, KeyKind::Function),
        key("÷", Action::Divide, KeyKind::Operator),
    ],
    [
        key("xʸ", Action::Power, KeyKind::Function),
        key("7", Action::Digit(7), KeyKind::Key),
        key("8", Action::Digit(8), KeyKind::Key),
        key("9", Action::Digit(9), KeyKind::Key),
        key("×", Action::Multiply, KeyKind::Operator),
    ],
    [
        key("10ˣ", Action::TenPow, KeyKind::Function),
        key("4", Action::Digit(4), KeyKind::Key),
        key("5", Action::Digit(5), KeyKind::Key),
        key("6", Action::Digit(6), KeyKind::Key),
        key("−", Action::Subtract, KeyKind::Operator),
    ],
    [
        key("log", Action::Log, KeyKind::Function),
        key("1", Action::Digit(1), KeyKind::Key),
        key("2", Action::Digit(2), KeyKind::Key),
        key("3", Action::Digit(3), KeyKind::Key),
        key("+", Action::Add, KeyKind::Operator),
    ],
    [
        key("ln", Action::Ln, KeyKind::Function),
        key("±", Action::ToggleSign, KeyKind::Function),
        key("0", Action::Digit(0), KeyKind::Key),
        key(".", Action::Decimal, KeyKind::Key),
        key("=", Action::Equals, KeyKind::Accent),
    ],
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAction {
    Base(Action),
    Extra(ScientificAction),
}

pub const FUNC_ITEMS: [(&str, KeyAction); 14] = [
    ("Abs", KeyAction::Base(Action::Abs)),
    ("Floor", KeyAction::Extra(ScientificAction::Floor)),
    ("Ceil", KeyAction::Extra(ScientificAction::Ceil)),
    ("Rand", KeyAction::Extra(ScientificAction::Rand)),
    ("DMS", KeyAction::Extra(ScientificAction::DmsConvert)),
    ("Degrees", KeyAction::Extra(ScientificAction::Degrees)),
    ("√", KeyAction::Base(Action::SquareRoot)),
    ("exp", KeyAction::Base(Action::Exp)),
    ("log", KeyAction::Base(Action::Log)),
    ("ln", KeyAction::Base(Action::Ln)),
    ("10ˣ", KeyAction::Base(Action::TenPow)),
    ("n!", KeyAction::Base(Action::Factorial)),
    ("x²", KeyAction::Base(Action::Square)),
    ("1/x", KeyAction::Base(Action::Reciprocal)),
];

const TRIG_NAMES: [[&str; 6]; 4] = [
    ["sin", "cos", "tan", "sec", "csc", "cot"],
    ["asin", "acos", "atan", "asec", "acsc", "acot"],
    ["sinh", "cosh", "tanh", "sech", "csch", "coth"],
    ["asinh", "acosh", "atanh", "asech", "acsch", "acoth"],
];

const TRIG_ACTIONS: [[KeyAction; 6]; 4] = [
    [
        KeyAction::Base(Action::Sin),
        KeyAction::Base(Action::Cos),
        KeyAction::Base(Action::Tan),
        KeyAction::Extra(ScientificAction::Sec),
        KeyAction::Extra(ScientificAction::Csc),
        KeyAction::Extra(ScientificAction::Cot),
    ],
    [
        KeyAction::Extra(ScientificAction::Asin),
        KeyAction::Extra(ScientificAction::Acos),
        KeyAction::Extra(ScientificAction::Atan),
        KeyAction::Extra(ScientificAction::Asec),
        KeyAction::Extra(ScientificAction::Acsc),
        KeyAction::Extra(ScientificAction::Acot),
    ],
    [
        KeyAction::Extra(ScientificAction::Sinh),
        KeyAction::Extra(ScientificAction::Cosh),
        KeyAction::Extra(ScientificAction::Tanh),
        KeyAction::Extra(ScientificAction::Sech),
        KeyAction::Extra(ScientificAction::Csch),
        KeyAction::Extra(ScientificAction::Coth),
    ],
    [
        KeyAction::Extra(ScientificAction::Asinh),
        KeyAction::Extra(ScientificAction::Acosh),
        KeyAction::Extra(ScientificAction::Atanh),
        KeyAction::Extra(ScientificAction::Asech),
        KeyAction::Extra(ScientificAction::Acsch),
        KeyAction::Extra(ScientificAction::Acoth),
    ],
];

pub fn trig_items(shift: bool, hyp: bool) -> [(&'static str, KeyAction); 6] {
    let index = (hyp as usize) * 2 + shift as usize;
    let (names, acts) = (TRIG_NAMES[index], TRIG_ACTIONS[index]);
    [
        (names[0], acts[0]),
        (names[1], acts[1]),
        (names[2], acts[2]),
        (names[3], acts[3]),
        (names[4], acts[4]),
        (names[5], acts[5]),
    ]
}

pub fn shifted_action(action: Action) -> Option<(&'static str, KeyAction)> {
    use Action::*;
    match action {
        Square => Some(("x³", KeyAction::Extra(ScientificAction::Cube))),
        SquareRoot => Some(("³√x", KeyAction::Extra(ScientificAction::Cbrt))),
        Power => Some(("ʸ√x", KeyAction::Extra(ScientificAction::YRoot))),
        TenPow => Some(("2ˣ", KeyAction::Extra(ScientificAction::TwoPow))),
        Log => Some(("log_y x", KeyAction::Extra(ScientificAction::LogBase))),
        Ln => Some(("eˣ", KeyAction::Base(Exp))),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_items_match_shift_hyp_periods() {
        assert_eq!(trig_items(false, true)[0].0, "sinh");
        assert_eq!(trig_items(true, false)[0].0, "asin");
        assert_eq!(trig_items(true, true)[0].0, "asinh");
        assert_eq!(trig_items(false, false).len(), 6);
        for (idx, expected) in ["sec", "csc", "cot"].into_iter().enumerate() {
            assert_eq!(trig_items(false, false)[idx + 3].0, expected);
        }
        assert_eq!(trig_items(true, false)[3].0, "asec");
        assert_eq!(trig_items(false, true)[4].0, "csch");
        assert_eq!(trig_items(true, true)[5].0, "acoth");
        assert_eq!(FUNC_ITEMS[10].0, "10ˣ");
        assert_eq!(FUNC_ITEMS[13].0, "1/x");
        for (_, label) in BUTTON_GRID.iter().flatten().map(|k| (k.action, k.label)) {
            assert!(!label.contains('\u{221B}'), "tofu cube-root label: {label}");
        }
        assert_eq!(
            FUNC_ITEMS
                .iter()
                .find(|(label, _)| *label == "DMS")
                .map(|(_, action)| *action),
            Some(KeyAction::Extra(ScientificAction::DmsConvert))
        );
        for action in [
            Action::SquareRoot,
            Action::Abs,
            Action::Exp,
            Action::Log,
            Action::Ln,
            Action::TenPow,
            Action::Factorial,
        ] {
            assert!(
                FUNC_ITEMS
                    .iter()
                    .any(|(_, item)| *item == KeyAction::Base(action))
            );
        }
    }

    #[test]
    fn shift_alternates_cover_official_keys() {
        assert_eq!(
            shifted_action(Action::Square),
            Some(("x³", KeyAction::Extra(ScientificAction::Cube)))
        );
        assert_eq!(
            shifted_action(Action::SquareRoot),
            Some(("³√x", KeyAction::Extra(ScientificAction::Cbrt)))
        );
        assert_eq!(
            shifted_action(Action::Power),
            Some(("ʸ√x", KeyAction::Extra(ScientificAction::YRoot)))
        );
        assert_eq!(
            shifted_action(Action::TenPow),
            Some(("2ˣ", KeyAction::Extra(ScientificAction::TwoPow)))
        );
        assert_eq!(
            shifted_action(Action::Log),
            Some(("log_y x", KeyAction::Extra(ScientificAction::LogBase)))
        );
        assert_eq!(
            shifted_action(Action::Ln),
            Some(("eˣ", KeyAction::Base(Action::Exp)))
        );
        for action in [Action::Add, Action::Digit(7), Action::Equals] {
            assert_eq!(shifted_action(action), None);
        }
    }
}
