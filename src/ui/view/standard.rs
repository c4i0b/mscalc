use crate::calc::Action;
use crate::i18n::{Language, text_label};

use super::{BACKSPACE_LABEL, ButtonKind, ButtonSpec, button};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayAction {
    CopyValue,
    #[allow(dead_code)]
    CopyExpression,
    Paste,
    #[allow(dead_code)]
    Clear,
}

impl DisplayAction {
    pub const MENU_ACTIONS: [DisplayAction; 2] = [DisplayAction::CopyValue, DisplayAction::Paste];
}

impl DisplayAction {
    pub fn label(self, language: Language) -> &'static str {
        let id = match self {
            Self::CopyValue => "display_copy_value",
            Self::CopyExpression => "display_copy_expression",
            Self::Paste => "display_paste",
            Self::Clear => "display_clear",
        };
        text_label(language, id)
    }

    pub fn accessible_label(self, language: Language) -> &'static str {
        let id = match self {
            Self::CopyValue => "display_copy_value_accessible",
            Self::CopyExpression => "display_copy_expression",
            Self::Paste => "display_paste",
            Self::Clear => "display_clear_accessible",
        };
        text_label(language, id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisplayMenuItem {
    pub action: DisplayAction,
    pub enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DisplayResponse {
    pub action: Option<DisplayAction>,
    pub menu_open: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisplayMenuState {
    pub can_paste: bool,
}

impl Default for DisplayMenuState {
    fn default() -> Self {
        Self { can_paste: true }
    }
}

impl DisplayMenuState {
    pub fn new(can_paste: bool) -> Self {
        Self { can_paste }
    }

    pub fn items(self) -> Vec<DisplayMenuItem> {
        vec![
            DisplayMenuItem {
                action: DisplayAction::MENU_ACTIONS[0],
                enabled: true,
            },
            DisplayMenuItem {
                action: DisplayAction::MENU_ACTIONS[1],
                enabled: self.can_paste,
            },
        ]
    }
}

pub const GRID_COLUMNS: usize = 4;
pub const GRID_ROWS: usize = 6;

pub const BUTTON_GRID: [[ButtonSpec; GRID_COLUMNS]; GRID_ROWS] = [
    [
        button("%", Action::Percent, ButtonKind::Function),
        button("CE", Action::ClearEntry, ButtonKind::Function),
        button("C", Action::Clear, ButtonKind::Function),
        button(BACKSPACE_LABEL, Action::Backspace, ButtonKind::Function),
    ],
    [
        button("1/x", Action::Reciprocal, ButtonKind::Function),
        button("x²", Action::Square, ButtonKind::Function),
        button("√", Action::SquareRoot, ButtonKind::Function),
        button("÷", Action::Divide, ButtonKind::Operator),
    ],
    [
        button("7", Action::Digit(7), ButtonKind::Key),
        button("8", Action::Digit(8), ButtonKind::Key),
        button("9", Action::Digit(9), ButtonKind::Key),
        button("×", Action::Multiply, ButtonKind::Operator),
    ],
    [
        button("4", Action::Digit(4), ButtonKind::Key),
        button("5", Action::Digit(5), ButtonKind::Key),
        button("6", Action::Digit(6), ButtonKind::Key),
        button("−", Action::Subtract, ButtonKind::Operator),
    ],
    [
        button("1", Action::Digit(1), ButtonKind::Key),
        button("2", Action::Digit(2), ButtonKind::Key),
        button("3", Action::Digit(3), ButtonKind::Key),
        button("+", Action::Add, ButtonKind::Operator),
    ],
    [
        button("±", Action::ToggleSign, ButtonKind::Function),
        button("0", Action::Digit(0), ButtonKind::Key),
        button(".", Action::Decimal, ButtonKind::Key),
        button("=", Action::Equals, ButtonKind::Accent),
    ],
];

pub const MEMORY_GRID: [ButtonSpec; 5] = [
    button("MC", Action::MemoryClear, ButtonKind::Function),
    button("MR", Action::MemoryRecall, ButtonKind::Function),
    button("M+", Action::MemoryAdd, ButtonKind::Function),
    button("M-", Action::MemorySubtract, ButtonKind::Function),
    button("MS", Action::MemoryStore, ButtonKind::Function),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_has_expected_buttons() {
        let expected: [[(&str, Action, ButtonKind); GRID_COLUMNS]; GRID_ROWS] = [
            [
                ("%", Action::Percent, ButtonKind::Function),
                ("CE", Action::ClearEntry, ButtonKind::Function),
                ("C", Action::Clear, ButtonKind::Function),
                ("⌫", Action::Backspace, ButtonKind::Function),
            ],
            [
                ("1/x", Action::Reciprocal, ButtonKind::Function),
                ("x²", Action::Square, ButtonKind::Function),
                ("√", Action::SquareRoot, ButtonKind::Function),
                ("÷", Action::Divide, ButtonKind::Operator),
            ],
            [
                ("7", Action::Digit(7), ButtonKind::Key),
                ("8", Action::Digit(8), ButtonKind::Key),
                ("9", Action::Digit(9), ButtonKind::Key),
                ("×", Action::Multiply, ButtonKind::Operator),
            ],
            [
                ("4", Action::Digit(4), ButtonKind::Key),
                ("5", Action::Digit(5), ButtonKind::Key),
                ("6", Action::Digit(6), ButtonKind::Key),
                ("−", Action::Subtract, ButtonKind::Operator),
            ],
            [
                ("1", Action::Digit(1), ButtonKind::Key),
                ("2", Action::Digit(2), ButtonKind::Key),
                ("3", Action::Digit(3), ButtonKind::Key),
                ("+", Action::Add, ButtonKind::Operator),
            ],
            [
                ("±", Action::ToggleSign, ButtonKind::Function),
                ("0", Action::Digit(0), ButtonKind::Key),
                (".", Action::Decimal, ButtonKind::Key),
                ("=", Action::Equals, ButtonKind::Accent),
            ],
        ];
        for row in 0..GRID_ROWS {
            for col in 0..GRID_COLUMNS {
                let spec = BUTTON_GRID[row][col];
                let (label, action, kind) = expected[row][col];
                assert_eq!(spec.label, label);
                assert_eq!(spec.action, action);
                assert_eq!(spec.kind, kind);
            }
        }
    }

    #[test]
    fn grid_labels_are_unique() {
        let mut labels = Vec::new();
        for row in &BUTTON_GRID {
            for spec in row {
                assert!(!labels.contains(&spec.label));
                labels.push(spec.label);
            }
        }
        assert_eq!(labels.len(), GRID_ROWS * GRID_COLUMNS);
    }

    #[test]
    fn memory_row_has_all_five_controls() {
        let actions: Vec<Action> = MEMORY_GRID.iter().map(|spec| spec.action).collect();
        assert_eq!(
            actions,
            vec![
                Action::MemoryClear,
                Action::MemoryRecall,
                Action::MemoryAdd,
                Action::MemorySubtract,
                Action::MemoryStore,
            ]
        );
        let labels: Vec<&str> = MEMORY_GRID.iter().map(|spec| spec.label).collect();
        assert_eq!(labels, vec!["MC", "MR", "M+", "M-", "MS"]);
    }

    #[test]
    fn display_menu_lists_only_copy_and_paste() {
        for can_paste in [true, false] {
            let state = DisplayMenuState::new(can_paste);
            let actions: Vec<DisplayAction> =
                state.items().iter().map(|item| item.action).collect();
            assert_eq!(actions, DisplayAction::MENU_ACTIONS);
            assert!(!actions.contains(&DisplayAction::CopyExpression));
            assert!(!actions.contains(&DisplayAction::Clear));
            let copy = state
                .items()
                .into_iter()
                .find(|item| item.action == DisplayAction::CopyValue)
                .expect("copy item");
            assert!(copy.enabled);
            let paste = state
                .items()
                .into_iter()
                .find(|item| item.action == DisplayAction::Paste)
                .expect("paste item");
            assert_eq!(paste.enabled, can_paste);
        }
    }

    #[test]
    fn display_action_labels_are_stable_and_accessible() {
        for language in Language::ALL {
            for action in [
                DisplayAction::CopyValue,
                DisplayAction::CopyExpression,
                DisplayAction::Paste,
                DisplayAction::Clear,
            ] {
                assert!(!action.label(language).is_empty());
                assert!(!action.accessible_label(language).is_empty());
            }
        }
        assert_eq!(DisplayAction::CopyValue.label(Language::En), "Copy");
        assert_eq!(
            DisplayAction::CopyValue.accessible_label(Language::En),
            "Copy value"
        );
        assert_eq!(DisplayAction::Paste.label(Language::En), "Paste");
        assert_eq!(DisplayAction::Paste.label(Language::PtBr), "Colar");
        assert_eq!(
            DisplayAction::CopyExpression.label(Language::En),
            "Copy expression"
        );
        assert_eq!(DisplayAction::Clear.label(Language::En), "Clear");
        assert_eq!(
            DisplayAction::Clear.accessible_label(Language::En),
            "Clear display"
        );
    }
}
