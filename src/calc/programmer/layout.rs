use super::{Base, BitWidth, ProgrammerAction, ShiftMode};

pub(crate) const COLUMNS: usize = 5;
pub(crate) const KEY_ROWS: usize = 6;
pub(crate) const KEY_GAP: f32 = 2.0;
pub(crate) const RADIX_ROW_HEIGHT: f32 = 20.0;
pub(crate) const RADIX_SPACING: f32 = 1.0;
pub(crate) const RADIX_GAP_AFTER: f32 = 4.0;
pub(crate) const RADIX_LABEL_WIDTH: f32 = 44.0;
pub(crate) const WIDTH_BAR_HEIGHT: f32 = 20.0;
pub(crate) const WIDTH_BUTTON_WIDTH: f32 = 88.0;
pub(crate) const MEMORY_BUTTON_WIDTH: f32 = 44.0;
pub(crate) const TOGGLE_BUTTON_WIDTH: f32 = 54.0;
pub(crate) const OPERATOR_ROW_HEIGHT: f32 = 44.0;
pub(crate) const PANEL_GAP: f32 = 2.0;
pub(crate) const MENU_ITEM_HEIGHT: f32 = 28.0;
pub(crate) const BIT_COLUMNS: usize = 16;
pub(crate) const BIT_ROWS: usize = 4;
pub(crate) const BIT_GAP: f32 = 2.0;
pub(crate) const BIT_NIBBLE_GAP: f32 = 6.0;
pub(crate) const BIT_LABEL_HEIGHT: f32 = 11.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ShiftMenuItem {
    Action(ProgrammerAction),
    Mode(ShiftMode),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MenuValue {
    Action(ProgrammerAction),
    Shift(ShiftMenuItem),
}
impl MenuValue {
    pub(crate) fn action(self) -> ProgrammerAction {
        match self {
            Self::Action(action) => action,
            Self::Shift(ShiftMenuItem::Action(action)) => action,
            Self::Shift(ShiftMenuItem::Mode(mode)) => ProgrammerAction::SetShiftMode(mode),
        }
    }
}
pub(crate) const BITWISE_OPTIONS: [(&str, MenuValue); 6] = [
    ("AND", MenuValue::Action(ProgrammerAction::BitAnd)),
    ("OR", MenuValue::Action(ProgrammerAction::BitOr)),
    ("NOT", MenuValue::Action(ProgrammerAction::BitNot)),
    ("NAND", MenuValue::Action(ProgrammerAction::BitNand)),
    ("NOR", MenuValue::Action(ProgrammerAction::BitNor)),
    ("XOR", MenuValue::Action(ProgrammerAction::BitXor)),
];
pub(crate) const SHIFT_MENU: [(&str, MenuValue); 8] = [
    (
        "Lsh",
        MenuValue::Shift(ShiftMenuItem::Action(ProgrammerAction::ShiftLeft)),
    ),
    (
        "Rsh",
        MenuValue::Shift(ShiftMenuItem::Action(ProgrammerAction::ShiftRight)),
    ),
    (
        "RoL",
        MenuValue::Shift(ShiftMenuItem::Action(ProgrammerAction::RotateLeftByOne)),
    ),
    (
        "RoR",
        MenuValue::Shift(ShiftMenuItem::Action(ProgrammerAction::RotateRightByOne)),
    ),
    (
        "Arithmetic",
        MenuValue::Shift(ShiftMenuItem::Mode(ShiftMode::Arithmetic)),
    ),
    (
        "Logical",
        MenuValue::Shift(ShiftMenuItem::Mode(ShiftMode::Logical)),
    ),
    (
        "Rotate",
        MenuValue::Shift(ShiftMenuItem::Mode(ShiftMode::Rotate)),
    ),
    (
        "Rotate through carry",
        MenuValue::Shift(ShiftMenuItem::Mode(ShiftMode::RotateThroughCarry)),
    ),
];
pub(crate) const MEMORY_OPTIONS: [(&str, MenuValue); 5] = [
    ("MC", MenuValue::Action(ProgrammerAction::MemoryClear)),
    ("MR", MenuValue::Action(ProgrammerAction::MemoryRecall)),
    ("M+", MenuValue::Action(ProgrammerAction::MemoryAdd)),
    ("M-", MenuValue::Action(ProgrammerAction::MemorySubtract)),
    ("MS", MenuValue::Action(ProgrammerAction::MemoryStore)),
];

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum OpenMenu {
    #[default]
    None,
    Bitwise,
    Shift,
    Memory,
}

pub(crate) fn menu_id(menu: OpenMenu) -> &'static str {
    match menu {
        OpenMenu::None => "",
        OpenMenu::Bitwise => "programmer-bitwise-menu",
        OpenMenu::Shift => "programmer-shift-menu",
        OpenMenu::Memory => "programmer-memory-menu",
    }
}

pub(crate) fn menu_options(menu: OpenMenu) -> &'static [(&'static str, MenuValue)] {
    match menu {
        OpenMenu::None => &[],
        OpenMenu::Bitwise => &BITWISE_OPTIONS,
        OpenMenu::Shift => &SHIFT_MENU,
        OpenMenu::Memory => &MEMORY_OPTIONS,
    }
}

pub(crate) fn menu_selected(menu: OpenMenu, mode: ShiftMode) -> Option<MenuValue> {
    match menu {
        OpenMenu::Shift => Some(MenuValue::Shift(ShiftMenuItem::Mode(mode))),
        _ => None,
    }
}

pub(crate) fn bit_rows(_width: BitWidth) -> usize {
    BIT_ROWS
}

pub(crate) fn bit_index(_width: BitWidth, row: usize, col: usize) -> Option<usize> {
    if row >= BIT_ROWS || col >= BIT_COLUMNS {
        return None;
    }
    Some(BIT_ROWS * BIT_COLUMNS - 1 - (row * BIT_COLUMNS + col))
}

pub(crate) fn bit_nibble_position(row: usize, group: usize) -> usize {
    let group = group.min(3);
    (BIT_ROWS - 1 - row) * BIT_COLUMNS + (BIT_COLUMNS - 4 - group * 4)
}

pub(crate) fn bit_cell_rect(
    area: (f32, f32),
    rows: usize,
    row: usize,
    col: usize,
) -> (f32, f32, f32, f32) {
    let (width, height) = area;
    let cols = BIT_COLUMNS as f32;
    let gaps_x = BIT_GAP * (cols - 4.0) + BIT_NIBBLE_GAP * 3.0;
    let cell_width = ((width - gaps_x) / cols).max(0.0);
    let rows_f = rows.max(1) as f32;
    let vertical = BIT_LABEL_HEIGHT * rows_f + BIT_GAP * (rows_f - 1.0);
    let cell_height = ((height - vertical) / rows_f).max(0.0);
    let col_f = col as f32;
    let x = col_f * (cell_width + BIT_GAP) + (col / 4) as f32 * (BIT_NIBBLE_GAP - BIT_GAP);
    let y = row as f32 * (cell_height + BIT_LABEL_HEIGHT + BIT_GAP);
    (x, y, cell_width, cell_height)
}

pub(crate) fn bit_label_rect(
    area: (f32, f32),
    rows: usize,
    row: usize,
    group: usize,
) -> (f32, f32, f32, f32) {
    let (x0, y0, _, h0) = bit_cell_rect(area, rows, row, group * 4);
    let (x3, _, w3, _) = bit_cell_rect(area, rows, row, group * 4 + 3);
    (x0, y0 + h0, (x3 + w3) - x0, BIT_LABEL_HEIGHT)
}

pub(crate) fn toggled_menu(current: OpenMenu, requested: OpenMenu) -> OpenMenu {
    if current == requested {
        OpenMenu::None
    } else {
        requested
    }
}

impl OpenMenu {
    pub(crate) fn toggle_if(self, clicked: bool, target: Self) -> Self {
        if clicked {
            toggled_menu(self, target)
        } else {
            self
        }
    }
}

pub(crate) fn option_accessible_label(label: &str) -> &str {
    match label {
        "AND" => "Bitwise AND",
        "OR" => "Bitwise OR",
        "NAND" => "Bitwise NAND",
        "NOR" => "Bitwise NOR",
        "XOR" => "Bitwise XOR",
        "NOT" => "Bitwise NOT",
        "Lsh" => "Left shift",
        "Rsh" => "Right shift",
        "RoL" => "Rotate left",
        "RoR" => "Rotate right",
        "Arithmetic" => "Arithmetic shift",
        "Logical" => "Logical shift",
        "Rotate" => "Rotate shift",
        "Rotate through carry" => "Rotate through carry shift",
        "MC" => "Memory clear",
        "MR" => "Memory recall",
        "M+" => "Memory add",
        "M-" => "Memory subtract",
        "MS" => "Memory store",
        other => other,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeyKind {
    Key,
    Function,
    Operator,
    Accent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct KeyCell {
    pub label: &'static str,
    pub action: Option<ProgrammerAction>,
    pub kind: KeyKind,
}

const fn cell(label: &'static str, action: ProgrammerAction, kind: KeyKind) -> KeyCell {
    KeyCell {
        label,
        action: Some(action),
        kind,
    }
}

const fn disabled(label: &'static str) -> KeyCell {
    KeyCell {
        label,
        action: None,
        kind: KeyKind::Function,
    }
}

pub(crate) const MAIN_GRID: [[KeyCell; COLUMNS]; KEY_ROWS] = [
    [
        cell("A", ProgrammerAction::Digit(10), KeyKind::Key),
        cell("Lsh", ProgrammerAction::ShiftLeft, KeyKind::Function),
        cell("Rsh", ProgrammerAction::ShiftRight, KeyKind::Function),
        cell("C/CE", ProgrammerAction::ClearEntry, KeyKind::Function),
        cell("⌫", ProgrammerAction::Backspace, KeyKind::Function),
    ],
    [
        cell("B", ProgrammerAction::Digit(11), KeyKind::Key),
        cell("(", ProgrammerAction::OpenParen, KeyKind::Function),
        cell(")", ProgrammerAction::CloseParen, KeyKind::Function),
        cell("%", ProgrammerAction::Modulo, KeyKind::Function),
        cell("÷", ProgrammerAction::Divide, KeyKind::Operator),
    ],
    [
        cell("C", ProgrammerAction::Digit(12), KeyKind::Key),
        cell("7", ProgrammerAction::Digit(7), KeyKind::Key),
        cell("8", ProgrammerAction::Digit(8), KeyKind::Key),
        cell("9", ProgrammerAction::Digit(9), KeyKind::Key),
        cell("×", ProgrammerAction::Multiply, KeyKind::Operator),
    ],
    [
        cell("D", ProgrammerAction::Digit(13), KeyKind::Key),
        cell("4", ProgrammerAction::Digit(4), KeyKind::Key),
        cell("5", ProgrammerAction::Digit(5), KeyKind::Key),
        cell("6", ProgrammerAction::Digit(6), KeyKind::Key),
        cell("−", ProgrammerAction::Subtract, KeyKind::Operator),
    ],
    [
        cell("E", ProgrammerAction::Digit(14), KeyKind::Key),
        cell("1", ProgrammerAction::Digit(1), KeyKind::Key),
        cell("2", ProgrammerAction::Digit(2), KeyKind::Key),
        cell("3", ProgrammerAction::Digit(3), KeyKind::Key),
        cell("+", ProgrammerAction::Add, KeyKind::Operator),
    ],
    [
        cell("F", ProgrammerAction::Digit(15), KeyKind::Key),
        cell("±", ProgrammerAction::ToggleSign, KeyKind::Function),
        cell("0", ProgrammerAction::Digit(0), KeyKind::Key),
        disabled("."),
        cell("=", ProgrammerAction::Equals, KeyKind::Accent),
    ],
];

pub(crate) fn shift_cells(mode: ShiftMode) -> [KeyCell; 2] {
    match mode {
        ShiftMode::Arithmetic | ShiftMode::Logical => [
            cell("Lsh", ProgrammerAction::ShiftLeft, KeyKind::Function),
            cell("Rsh", ProgrammerAction::ShiftRight, KeyKind::Function),
        ],
        ShiftMode::Rotate => [
            cell("RoL", ProgrammerAction::RotateLeftByOne, KeyKind::Function),
            cell("RoR", ProgrammerAction::RotateRightByOne, KeyKind::Function),
        ],
        ShiftMode::RotateThroughCarry => [
            cell(
                "RoL",
                ProgrammerAction::RotateLeftThroughCarryByOne,
                KeyKind::Function,
            ),
            cell(
                "RoR",
                ProgrammerAction::RotateRightThroughCarryByOne,
                KeyKind::Function,
            ),
        ],
    }
}

pub(crate) fn keypad_row(index: usize, mode: ShiftMode) -> [KeyCell; COLUMNS] {
    let mut row = MAIN_GRID[index];
    if index == 0 {
        let [left, right] = shift_cells(mode);
        row[1] = left;
        row[2] = right;
    }
    row
}

pub(crate) fn action_enabled(action: ProgrammerAction, base: Base, error: bool) -> bool {
    if error {
        return match action {
            ProgrammerAction::Digit(digit) => u32::from(digit) < base.radix(),
            ProgrammerAction::Clear | ProgrammerAction::ClearEntry => true,
            _ => false,
        };
    }
    match action {
        ProgrammerAction::Digit(digit) => u32::from(digit) < base.radix(),
        _ => true,
    }
}

pub(crate) fn radix_block_height(rows: usize) -> f32 {
    RADIX_ROW_HEIGHT * rows as f32 + RADIX_SPACING * rows.saturating_sub(1) as f32 + RADIX_GAP_AFTER
}

pub(crate) fn panel_block_height() -> f32 {
    WIDTH_BAR_HEIGHT + PANEL_GAP + OPERATOR_ROW_HEIGHT + PANEL_GAP
}

pub(crate) fn bit_panel_height(available_height: f32, radix_rows: usize) -> f32 {
    (available_height - radix_block_height(radix_rows) - WIDTH_BAR_HEIGHT - PANEL_GAP).max(0.0)
}

pub(crate) fn keypad_available(
    available_width: f32,
    available_height: f32,
    radix_rows: usize,
) -> (f32, f32) {
    (
        available_width,
        (available_height - radix_block_height(radix_rows) - panel_block_height()).max(0.0),
    )
}

pub(crate) fn keypad_button_size(available_width: f32, available_height: f32) -> (f32, f32) {
    let width = ((available_width - KEY_GAP * (COLUMNS as f32 - 1.0)) / COLUMNS as f32).max(0.0);
    let height =
        ((available_height - KEY_GAP * (KEY_ROWS as f32 - 1.0)) / KEY_ROWS as f32).max(0.0);
    (width, height)
}

#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
