use super::*;
use crate::calc::Programmer;

#[test]
fn grid_matches_official_programmer_layout() {
    let expected = [
        "A:Some(Digit(10)) Lsh:Some(ShiftLeft) Rsh:Some(ShiftRight) C/CE:Some(ClearEntry) ⌫:Some(Backspace)",
        "B:Some(Digit(11)) (:Some(OpenParen) ):Some(CloseParen) %:Some(Modulo) ÷:Some(Divide)",
        "C:Some(Digit(12)) 7:Some(Digit(7)) 8:Some(Digit(8)) 9:Some(Digit(9)) ×:Some(Multiply)",
        "D:Some(Digit(13)) 4:Some(Digit(4)) 5:Some(Digit(5)) 6:Some(Digit(6)) −:Some(Subtract)",
        "E:Some(Digit(14)) 1:Some(Digit(1)) 2:Some(Digit(2)) 3:Some(Digit(3)) +:Some(Add)",
        "F:Some(Digit(15)) ±:Some(ToggleSign) 0:Some(Digit(0)) .:None =:Some(Equals)",
    ];
    for (row, expected_row) in MAIN_GRID.iter().zip(expected) {
        let actual: Vec<String> = row
            .iter()
            .map(|cell| format!("{}:{:?}", cell.label, cell.action))
            .collect();
        assert_eq!(actual.join(" "), expected_row);
        assert_eq!(row[0].kind, KeyKind::Key);
    }
    assert_eq!(MAIN_GRID[5][3].kind, KeyKind::Function);
}

#[test]
fn menus_cover_bitwise_nand_nor_and_shift_actions() {
    let mut actions: Vec<ProgrammerAction> = MAIN_GRID
        .iter()
        .flatten()
        .filter_map(|cell| cell.action)
        .collect();
    actions.extend(
        BITWISE_OPTIONS
            .iter()
            .filter_map(|&(_, value)| match value {
                MenuValue::Action(action) => Some(action),
                _ => None,
            }),
    );
    let shift_actions: Vec<ProgrammerAction> = SHIFT_MENU
        .iter()
        .filter_map(|&(_, value)| match value {
            MenuValue::Shift(ShiftMenuItem::Action(action)) => Some(action),
            _ => None,
        })
        .collect();
    let shift_modes: Vec<ShiftMode> = SHIFT_MENU
        .iter()
        .filter_map(|&(_, value)| match value {
            MenuValue::Shift(ShiftMenuItem::Mode(mode)) => Some(mode),
            _ => None,
        })
        .collect();
    actions.extend(shift_actions.iter().copied());
    actions.extend(MEMORY_OPTIONS.iter().filter_map(|&(_, value)| match value {
        MenuValue::Action(action) => Some(action),
        _ => None,
    }));
    for action in [
        ProgrammerAction::Digit(15),
        ProgrammerAction::Add,
        ProgrammerAction::Modulo,
        ProgrammerAction::OpenParen,
        ProgrammerAction::CloseParen,
        ProgrammerAction::BitAnd,
        ProgrammerAction::BitOr,
        ProgrammerAction::BitXor,
        ProgrammerAction::BitNand,
        ProgrammerAction::BitNor,
        ProgrammerAction::BitNot,
        ProgrammerAction::ShiftLeft,
        ProgrammerAction::ShiftRight,
        ProgrammerAction::RotateLeftByOne,
        ProgrammerAction::RotateRightByOne,
        ProgrammerAction::MemoryClear,
        ProgrammerAction::MemoryRecall,
        ProgrammerAction::MemoryAdd,
        ProgrammerAction::MemorySubtract,
        ProgrammerAction::MemoryStore,
        ProgrammerAction::Equals,
    ] {
        assert!(actions.contains(&action), "missing {action:?}");
    }
    assert_eq!(
        BITWISE_OPTIONS.map(|(_, value)| value),
        [
            MenuValue::Action(ProgrammerAction::BitAnd),
            MenuValue::Action(ProgrammerAction::BitOr),
            MenuValue::Action(ProgrammerAction::BitNot),
            MenuValue::Action(ProgrammerAction::BitNand),
            MenuValue::Action(ProgrammerAction::BitNor),
            MenuValue::Action(ProgrammerAction::BitXor),
        ]
    );
    assert_eq!(
        shift_actions,
        [
            ProgrammerAction::ShiftLeft,
            ProgrammerAction::ShiftRight,
            ProgrammerAction::RotateLeftByOne,
            ProgrammerAction::RotateRightByOne,
        ]
    );
    assert_eq!(
        shift_modes,
        [
            ShiftMode::Arithmetic,
            ShiftMode::Logical,
            ShiftMode::Rotate,
            ShiftMode::RotateThroughCarry,
        ]
    );
    assert_eq!(MEMORY_OPTIONS.len(), 5);
    assert_eq!(option_accessible_label("NAND"), "Bitwise NAND");
    assert_eq!(option_accessible_label("NOR"), "Bitwise NOR");
    assert_eq!(option_accessible_label("RoL"), "Rotate left");
    assert_eq!(option_accessible_label("RoR"), "Rotate right");
    assert_eq!(
        option_accessible_label("Rotate through carry"),
        "Rotate through carry shift"
    );
}

#[test]
fn row_zero_buttons_follow_the_selected_shift_mode() {
    let expected = [
        (
            ShiftMode::Arithmetic,
            "Lsh:Some(ShiftLeft) Rsh:Some(ShiftRight)",
        ),
        (
            ShiftMode::Logical,
            "Lsh:Some(ShiftLeft) Rsh:Some(ShiftRight)",
        ),
        (
            ShiftMode::Rotate,
            "RoL:Some(RotateLeftByOne) RoR:Some(RotateRightByOne)",
        ),
        (
            ShiftMode::RotateThroughCarry,
            "RoL:Some(RotateLeftThroughCarryByOne) RoR:Some(RotateRightThroughCarryByOne)",
        ),
    ];
    for (mode, labels) in expected {
        let row = keypad_row(0, mode);
        let actual = format!(
            "{}:{:?} {}:{:?}",
            row[1].label, row[1].action, row[2].label, row[2].action
        );
        assert_eq!(actual, labels, "{mode:?}");
        assert_eq!(row[1].kind, KeyKind::Function);
        assert_eq!(row[2].kind, KeyKind::Function);
        assert_eq!(row[0].label, "A");
        assert_eq!(row[3].label, "C/CE");
        assert_eq!(row[4].label, "⌫");
    }
}

#[test]
fn base_accessible_labels_are_official_full_names() {
    assert_eq!(Base::Hex.accessible_label(), "HexaDecimal");
    assert_eq!(Base::Dec.accessible_label(), "Decimal");
    assert_eq!(Base::Oct.accessible_label(), "Octal");
    assert_eq!(Base::Bin.accessible_label(), "Binary");
}

#[test]
fn bit_grid_always_renders_four_rows_of_sixteen_bits() {
    for width in [
        BitWidth::Byte,
        BitWidth::Word,
        BitWidth::Dword,
        BitWidth::Qword,
    ] {
        assert_eq!(bit_rows(width), 4);
        assert_eq!(bit_index(width, 0, 0), Some(63));
        assert_eq!(bit_index(width, 0, 15), Some(48));
        assert_eq!(bit_index(width, 3, 15), Some(0));
        assert_eq!(bit_index(width, 0, 16), None);
        assert_eq!(bit_index(width, 4, 0), None);
    }
    assert_eq!(bit_index(BitWidth::Byte, 3, 15), Some(0));
    let labels: Vec<usize> = (0..BIT_ROWS)
        .flat_map(|row| (0..4).map(move |group| bit_nibble_position(row, group)))
        .collect();
    assert_eq!(
        labels,
        [60, 56, 52, 48, 44, 40, 36, 32, 28, 24, 20, 16, 12, 8, 4, 0]
    );
}

#[test]
fn bit_grid_geometry_fits_area_groups_nibbles_and_labels() {
    let area = (350.0, 263.0);
    let rows = BIT_ROWS;
    let (x, _, w, _) = bit_cell_rect(area, rows, 0, 15);
    assert!((x + w - area.0).abs() < 0.01, "right edge {}", x + w);
    let (lx, ly, lw, lh) = bit_label_rect(area, rows, rows - 1, 3);
    assert!((lx + lw - area.0).abs() < 0.01, "label right {}", lx + lw);
    assert!((ly + lh - area.1).abs() < 0.01, "bottom edge {}", ly + lh);
    let (x0, _, w0, _) = bit_cell_rect(area, rows, 0, 0);
    let (x1, _, _, _) = bit_cell_rect(area, rows, 0, 1);
    let (x3, _, w3, _) = bit_cell_rect(area, rows, 0, 3);
    let (x4, _, _, _) = bit_cell_rect(area, rows, 0, 4);
    let normal_gap = x1 - (x0 + w0);
    let nibble_gap = x4 - (x3 + w3);
    assert!((normal_gap - BIT_GAP).abs() < 0.01);
    assert!((nibble_gap - BIT_NIBBLE_GAP).abs() < 0.01);
    let (_, y, _, h) = bit_cell_rect(area, rows, rows - 1, 0);
    assert!(w > 15.0 && h > 20.0, "cell {w}x{h} at {y}");
}

#[test]
fn hex_digits_follow_active_base_and_error_state() {
    assert!(action_enabled(ProgrammerAction::Digit(9), Base::Dec, false));
    assert!(!action_enabled(
        ProgrammerAction::Digit(10),
        Base::Dec,
        false
    ));
    assert!(action_enabled(
        ProgrammerAction::Digit(15),
        Base::Hex,
        false
    ));
    assert!(!action_enabled(
        ProgrammerAction::Digit(8),
        Base::Oct,
        false
    ));
    assert!(!action_enabled(
        ProgrammerAction::Digit(2),
        Base::Bin,
        false
    ));
    assert!(action_enabled(ProgrammerAction::Add, Base::Bin, false));
}

#[test]
fn error_state_enables_only_digits_and_clear() {
    for action in [
        ProgrammerAction::Digit(7),
        ProgrammerAction::Clear,
        ProgrammerAction::ClearEntry,
    ] {
        assert!(action_enabled(action, Base::Dec, true), "{action:?}");
    }
    for action in [
        ProgrammerAction::Add,
        ProgrammerAction::BitAnd,
        ProgrammerAction::BitNand,
        ProgrammerAction::ShiftLeft,
        ProgrammerAction::RotateLeftByOne,
        ProgrammerAction::Modulo,
        ProgrammerAction::OpenParen,
        ProgrammerAction::CloseParen,
        ProgrammerAction::ToggleSign,
        ProgrammerAction::MemoryStore,
        ProgrammerAction::Equals,
    ] {
        assert!(!action_enabled(action, Base::Dec, true), "{action:?}");
    }
    assert!(!action_enabled(
        ProgrammerAction::Digit(10),
        Base::Dec,
        true
    ));
    assert!(action_enabled(ProgrammerAction::Digit(15), Base::Hex, true));
}

#[test]
fn layout_fits_360x540_with_official_key_geometry() {
    let available_width = 350.0;
    let available_height = 372.0;
    let (keypad_width, keypad_height) = keypad_available(available_width, available_height, 4);
    assert!((keypad_width - 350.0).abs() < 0.01);
    let (width, height) = keypad_button_size(keypad_width, keypad_height);
    assert!((width - 68.4).abs() < 0.01, "key width {width}");
    assert!((34.0..=37.0).contains(&height), "key height {height}");
    let used = radix_block_height(4)
        + panel_block_height()
        + height * KEY_ROWS as f32
        + KEY_GAP * (KEY_ROWS as f32 - 1.0);
    assert!((used - available_height).abs() < 0.01, "used {used}");
    let bits = bit_panel_height(available_height, 4);
    assert!(bits > keypad_height + OPERATOR_ROW_HEIGHT);
    let used_bits = radix_block_height(4) + WIDTH_BAR_HEIGHT + PANEL_GAP + bits;
    assert!(
        (used_bits - available_height).abs() < 0.01,
        "used bits {used_bits}"
    );
}

#[test]
fn radix_rows_cover_all_four_bases_in_official_order() {
    let rows = Programmer::new().display_rows();
    let bases: Vec<Base> = rows.iter().map(|(base, _)| *base).collect();
    assert_eq!(bases, [Base::Hex, Base::Dec, Base::Oct, Base::Bin]);
}

#[test]
fn width_cycles_qword_dword_word_byte() {
    let mut width = BitWidth::Qword;
    let expected = [
        BitWidth::Dword,
        BitWidth::Word,
        BitWidth::Byte,
        BitWidth::Qword,
    ];
    for next in expected {
        width = width.next();
        assert_eq!(width, next);
    }
}
