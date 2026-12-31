use super::*;

fn plain() -> Programmer {
    Programmer::with_format(FormatOptions {
        grouping: false,
        ..FormatOptions::default()
    })
}

fn run(actions: &[ProgrammerAction]) -> Programmer {
    let mut calc = plain();
    for &action in actions {
        calc.handle(action);
    }
    calc
}

fn then(mut calc: Programmer, actions: &[ProgrammerAction]) -> Programmer {
    for &action in actions {
        calc.handle(action);
    }
    calc
}

fn digits(text: &str) -> Vec<ProgrammerAction> {
    text.chars()
        .map(|ch| ProgrammerAction::Digit(ch.to_digit(16).expect("hex digit") as u8))
        .collect()
}

fn hex_actions(width: BitWidth, text: &str, tail: &[ProgrammerAction]) -> Vec<ProgrammerAction> {
    let mut actions = vec![
        ProgrammerAction::SetWidth(width),
        ProgrammerAction::SetBase(Base::Hex),
    ];
    actions.extend(digits(text));
    actions.extend_from_slice(tail);
    actions
}

#[test]
fn rotates_left_and_right_respect_width_and_count() {
    let byte =
        |text: &str, tail: &[ProgrammerAction]| run(&hex_actions(BitWidth::Byte, text, tail));
    let calc = byte(
        "81",
        &[
            ProgrammerAction::RotateLeft,
            ProgrammerAction::Digit(1),
            ProgrammerAction::Equals,
        ],
    );
    assert_eq!(calc.display(), "3");
    assert_eq!(calc.expression(), "81 ROL 1 =");
    let repeated = then(calc, &[ProgrammerAction::Equals]);
    assert_eq!(repeated.display(), "6");
    assert_eq!(repeated.expression(), "3 ROL 1 =");
    assert_eq!(
        byte(
            "81",
            &[
                ProgrammerAction::RotateRight,
                ProgrammerAction::Digit(1),
                ProgrammerAction::Equals
            ]
        )
        .display(),
        "C0"
    );
    assert_eq!(
        byte(
            "81",
            &[
                ProgrammerAction::RotateLeft,
                ProgrammerAction::Digit(8),
                ProgrammerAction::Equals
            ]
        )
        .display(),
        "81"
    );
    assert_eq!(
        byte(
            "81",
            &[
                ProgrammerAction::RotateLeft,
                ProgrammerAction::Digit(9),
                ProgrammerAction::Equals
            ]
        )
        .display(),
        "3"
    );
    let word = run(&hex_actions(
        BitWidth::Word,
        "8001",
        &[
            ProgrammerAction::RotateLeft,
            ProgrammerAction::Digit(4),
            ProgrammerAction::Equals,
        ],
    ));
    assert_eq!(word.display(), "18");
    let dword = run(&hex_actions(
        BitWidth::Dword,
        "12345678",
        &[
            ProgrammerAction::RotateLeft,
            ProgrammerAction::Digit(8),
            ProgrammerAction::Equals,
        ],
    ));
    assert_eq!(dword.display(), "34567812");
    let ror = run(&hex_actions(
        BitWidth::Dword,
        "12345678",
        &[
            ProgrammerAction::RotateRight,
            ProgrammerAction::Digit(8),
            ProgrammerAction::Equals,
        ],
    ));
    assert_eq!(ror.display(), "78123456");
    let qword = run(&hex_actions(
        BitWidth::Qword,
        "8000000000000000",
        &[
            ProgrammerAction::RotateLeft,
            ProgrammerAction::Digit(1),
            ProgrammerAction::Equals,
        ],
    ));
    assert_eq!(qword.display(), "1");
    let qword_right = run(&hex_actions(
        BitWidth::Qword,
        "8000000000000000",
        &[
            ProgrammerAction::RotateRight,
            ProgrammerAction::Digit(1),
            ProgrammerAction::Equals,
        ],
    ));
    assert_eq!(qword_right.display(), "4000000000000000");
}

#[test]
fn shift_mode_selects_arithmetic_logical_and_rotate_right_shift() {
    let calc = plain();
    assert_eq!(calc.shift_mode(), ShiftMode::Arithmetic);
    let byte_shift = |mode: ShiftMode, text: &str, tail: &[ProgrammerAction]| {
        let mut actions = hex_actions(BitWidth::Byte, text, &[]);
        actions.push(ProgrammerAction::SetShiftMode(mode));
        actions.extend_from_slice(tail);
        run(&actions)
    };
    let arithmetic = byte_shift(
        ShiftMode::Arithmetic,
        "80",
        &[
            ProgrammerAction::ShiftRight,
            ProgrammerAction::Digit(1),
            ProgrammerAction::Equals,
        ],
    );
    assert_eq!(arithmetic.display(), "C0");
    let logical = byte_shift(
        ShiftMode::Logical,
        "80",
        &[
            ProgrammerAction::ShiftRight,
            ProgrammerAction::Digit(1),
            ProgrammerAction::Equals,
        ],
    );
    assert_eq!(logical.display(), "40");
    assert_eq!(logical.expression(), "80 >> 1 =");
    let over = byte_shift(
        ShiftMode::Logical,
        "80",
        &[
            ProgrammerAction::ShiftRight,
            ProgrammerAction::Digit(8),
            ProgrammerAction::Equals,
        ],
    );
    assert_eq!(over.error(), Some(CalcError::UndefinedResult));
    assert_eq!(over.display(), "Result is undefined");
    let rotate = byte_shift(
        ShiftMode::Rotate,
        "81",
        &[
            ProgrammerAction::ShiftRight,
            ProgrammerAction::Digit(1),
            ProgrammerAction::Equals,
        ],
    );
    assert_eq!(rotate.display(), "C0");
    let rotate_left = byte_shift(
        ShiftMode::Rotate,
        "81",
        &[
            ProgrammerAction::ShiftLeft,
            ProgrammerAction::Digit(1),
            ProgrammerAction::Equals,
        ],
    );
    assert_eq!(rotate_left.display(), "3");
    let left_logical = byte_shift(
        ShiftMode::Logical,
        "81",
        &[
            ProgrammerAction::ShiftLeft,
            ProgrammerAction::Digit(1),
            ProgrammerAction::Equals,
        ],
    );
    assert_eq!(left_logical.display(), "2");
    let mut actions = vec![ProgrammerAction::SetBase(Base::Hex)];
    actions.extend(digits("8000000000000000"));
    actions.extend([
        ProgrammerAction::SetShiftMode(ShiftMode::Logical),
        ProgrammerAction::ShiftRight,
        ProgrammerAction::Digit(1),
        ProgrammerAction::Equals,
    ]);
    let qword = run(&actions);
    assert_eq!(qword.display(), "4000000000000000");
}

#[test]
fn toggle_bit_updates_entry_result_and_pending_operand() {
    let entering = run(&[
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::ToggleBit(4),
    ]);
    assert_eq!(entering.display(), "10");
    assert_eq!(entering.value_bits(), 0x10);
    let cleared = then(entering, &[ProgrammerAction::ToggleBit(4)]);
    assert_eq!(cleared.display(), "0");
    let byte_ignored = run(&hex_actions(
        BitWidth::Byte,
        "FF",
        &[
            ProgrammerAction::ToggleBit(8),
            ProgrammerAction::ToggleBit(255),
        ],
    ));
    assert_eq!(byte_ignored.display(), "FF");
    let completed = run(&hex_actions(
        BitWidth::Byte,
        "0F",
        &[
            ProgrammerAction::Add,
            ProgrammerAction::Digit(0),
            ProgrammerAction::Equals,
            ProgrammerAction::ToggleBit(4),
        ],
    ));
    assert_eq!(completed.display(), "1F");
    assert_eq!(completed.expression(), "1F =");
    let pending = run(&hex_actions(
        BitWidth::Byte,
        "1",
        &[
            ProgrammerAction::Add,
            ProgrammerAction::ToggleBit(1),
            ProgrammerAction::Equals,
        ],
    ));
    assert_eq!(pending.display(), "4");
    assert_eq!(pending.expression(), "1 + 3 =");
    let error = run(&[
        ProgrammerAction::Digit(1),
        ProgrammerAction::Divide,
        ProgrammerAction::Digit(0),
        ProgrammerAction::Equals,
        ProgrammerAction::ToggleBit(2),
    ]);
    assert_eq!(error.display(), "4");
    assert_eq!(error.error(), None);
    let word = run(&hex_actions(
        BitWidth::Word,
        "0",
        &[ProgrammerAction::ToggleBit(15)],
    ));
    assert_eq!(word.display(), "8000");
    let dword = run(&hex_actions(
        BitWidth::Dword,
        "0",
        &[ProgrammerAction::ToggleBit(31)],
    ));
    assert_eq!(dword.display(), "80000000");
    let qword = run(&[
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::ToggleBit(63),
    ]);
    assert_eq!(qword.display(), "8000000000000000");
}

#[test]
fn memory_actions_store_accumulate_recall_and_clear_with_width() {
    let mut calc = run(&hex_actions(BitWidth::Byte, "10", &[]));
    assert!(!calc.has_memory());
    calc.handle(ProgrammerAction::MemoryRecall);
    assert_eq!(calc.display(), "10");
    calc.handle(ProgrammerAction::MemoryStore);
    assert!(calc.has_memory());
    assert_eq!(calc.memory(), Some(0x10));
    calc.handle(ProgrammerAction::Clear);
    calc.handle(ProgrammerAction::Digit(2));
    calc.handle(ProgrammerAction::MemoryAdd);
    assert_eq!(calc.memory(), Some(0x12));
    calc.handle(ProgrammerAction::Clear);
    calc.handle(ProgrammerAction::Digit(2));
    calc.handle(ProgrammerAction::MemorySubtract);
    assert_eq!(calc.memory(), Some(0x10));
    calc.handle(ProgrammerAction::Clear);
    calc.handle(ProgrammerAction::MemoryRecall);
    assert_eq!(calc.display(), "10");
    calc.handle(ProgrammerAction::Clear);
    calc.handle(ProgrammerAction::Digit(1));
    calc.handle(ProgrammerAction::Add);
    calc.handle(ProgrammerAction::MemoryRecall);
    assert_eq!(calc.expression(), "1 + 10");
    calc.handle(ProgrammerAction::Equals);
    assert_eq!(calc.display(), "11");
    assert_eq!(calc.expression(), "1 + 10 =");
    calc.handle(ProgrammerAction::SetWidth(BitWidth::Word));
    assert_eq!(calc.memory(), Some(0x10));
    calc.handle(ProgrammerAction::MemoryClear);
    assert!(!calc.has_memory());
    assert_eq!(calc.memory(), None);

    let mut wrapping = run(&hex_actions(
        BitWidth::Byte,
        "FF",
        &[ProgrammerAction::MemoryStore],
    ));
    wrapping.handle(ProgrammerAction::Clear);
    wrapping.handle(ProgrammerAction::Digit(1));
    wrapping.handle(ProgrammerAction::MemoryAdd);
    assert_eq!(wrapping.memory(), Some(0));
    wrapping.handle(ProgrammerAction::MemorySubtract);
    assert_eq!(wrapping.memory(), Some(0xFF));

    let mut resized = run(&hex_actions(
        BitWidth::Byte,
        "FF",
        &[ProgrammerAction::MemoryStore],
    ));
    resized.handle(ProgrammerAction::SetWidth(BitWidth::Word));
    assert_eq!(resized.memory(), Some(0xFFFF));
    resized.handle(ProgrammerAction::MemoryRecall);
    assert_eq!(resized.display(), "FFFF");
}

#[test]
fn rotate_through_carry_uses_persistent_carry_and_resets_on_clear_and_error() {
    let mut calc = run(&hex_actions(BitWidth::Byte, "80", &[]));
    assert!(!calc.carry());
    calc.handle(ProgrammerAction::RotateLeftByOne);
    assert_eq!(calc.display(), "1");
    assert!(calc.carry(), "RoL latches the shifted-out bit");
    calc.handle(ProgrammerAction::RotateLeftThroughCarryByOne);
    assert_eq!(calc.display(), "3");
    assert!(!calc.carry());
    calc.handle(ProgrammerAction::RotateLeftThroughCarryByOne);
    assert_eq!(calc.display(), "6");

    let mut right = run(&hex_actions(BitWidth::Byte, "1", &[]));
    right.handle(ProgrammerAction::RotateRightByOne);
    assert_eq!(right.display(), "80");
    assert!(right.carry());
    right.handle(ProgrammerAction::RotateRightThroughCarryByOne);
    assert_eq!(right.display(), "C0");
    assert!(!right.carry());
    right.handle(ProgrammerAction::RotateRightThroughCarryByOne);
    assert_eq!(right.display(), "60");

    let mut wide = run(&hex_actions(BitWidth::Byte, "80", &[]));
    wide.handle(ProgrammerAction::RotateLeftByOne);
    assert!(wide.carry());
    wide.handle(ProgrammerAction::Clear);
    assert_eq!(wide.display(), "0");
    assert!(!wide.carry(), "Clear resets carry");

    let mut erased = run(&hex_actions(BitWidth::Byte, "80", &[]));
    erased.handle(ProgrammerAction::RotateLeftByOne);
    assert!(erased.carry());
    erased.handle(ProgrammerAction::Divide);
    erased.handle(ProgrammerAction::Digit(0));
    erased.handle(ProgrammerAction::Equals);
    assert_eq!(erased.error(), Some(CalcError::DivideByZero));
    assert!(!erased.carry(), "error resets carry");
}

#[test]
fn error_recovery_is_limited_to_digits_clear_and_clear_entry() {
    let failed = || {
        run(&[
            ProgrammerAction::SetWidth(BitWidth::Byte),
            ProgrammerAction::SetBase(Base::Hex),
            ProgrammerAction::Digit(1),
            ProgrammerAction::Divide,
            ProgrammerAction::Digit(0),
            ProgrammerAction::Equals,
        ])
    };
    for action in [
        ProgrammerAction::Add,
        ProgrammerAction::ShiftLeft,
        ProgrammerAction::RotateLeftByOne,
        ProgrammerAction::RotateLeftThroughCarryByOne,
        ProgrammerAction::Equals,
    ] {
        let calc = then(failed(), &[action]);
        assert_eq!(calc.error(), Some(CalcError::DivideByZero), "{action:?}");
    }
    let cleared = then(failed(), &[ProgrammerAction::Clear]);
    assert_eq!(cleared.error(), None);
    assert_eq!(cleared.display(), "0");
    assert_eq!(cleared.base(), Base::Hex);
    assert_eq!(cleared.width(), BitWidth::Byte);
    let ce = then(failed(), &[ProgrammerAction::ClearEntry]);
    assert_eq!(ce.error(), None);
    assert_eq!(ce.display(), "0");
    let digit = then(failed(), &[ProgrammerAction::Digit(7)]);
    assert_eq!(digit.error(), None);
    assert_eq!(digit.display(), "7");
}

#[test]
fn set_shift_mode_recovers_error_and_preserves_selected_mode() {
    let failed = run(&[
        ProgrammerAction::SetWidth(BitWidth::Byte),
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::Digit(1),
        ProgrammerAction::Divide,
        ProgrammerAction::Digit(0),
        ProgrammerAction::Equals,
    ]);
    let recovered = then(
        failed,
        &[ProgrammerAction::SetShiftMode(
            ShiftMode::RotateThroughCarry,
        )],
    );
    assert_eq!(recovered.error(), None);
    assert_eq!(recovered.display(), "0");
    assert_eq!(recovered.shift_mode(), ShiftMode::RotateThroughCarry);
    assert_eq!(recovered.base(), Base::Hex);
    assert_eq!(recovered.width(), BitWidth::Byte);
    assert!(!recovered.carry());
}
