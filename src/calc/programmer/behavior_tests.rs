use super::*;

fn plain() -> Programmer {
    Programmer::with_format(FormatOptions {
        grouping: false,
        ..FormatOptions::default()
    })
}

fn run_with(mut calc: Programmer, actions: &[ProgrammerAction]) -> Programmer {
    for &action in actions {
        calc.handle(action);
    }
    calc
}

fn run(actions: &[ProgrammerAction]) -> Programmer {
    run_with(plain(), actions)
}

fn hex_actions(width: BitWidth, text: &str) -> Vec<ProgrammerAction> {
    let mut actions = vec![
        ProgrammerAction::SetWidth(width),
        ProgrammerAction::SetBase(Base::Hex),
    ];
    actions.extend(
        text.chars()
            .map(|ch| ProgrammerAction::Digit(ch.to_digit(16).expect("hex digit") as u8)),
    );
    actions
}

#[test]
fn nand_and_nor_are_masked_to_width_and_follow_precedence() {
    let calc = run(&[
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::Digit(12),
        ProgrammerAction::BitNand,
        ProgrammerAction::Digit(10),
        ProgrammerAction::Equals,
    ]);
    assert_eq!(calc.display(), "FFFFFFFFFFFFFFF7");
    assert_eq!(calc.expression(), "C NAND A =");
    let calc = run(&[
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::Digit(12),
        ProgrammerAction::BitNor,
        ProgrammerAction::Digit(10),
        ProgrammerAction::Equals,
    ]);
    assert_eq!(calc.display(), "FFFFFFFFFFFFFFF1");
    assert_eq!(calc.expression(), "C NOR A =");

    let mut actions = hex_actions(BitWidth::Byte, "F");
    actions.extend([
        ProgrammerAction::BitNand,
        ProgrammerAction::Digit(15),
        ProgrammerAction::Digit(0),
        ProgrammerAction::Equals,
    ]);
    assert_eq!(run(&actions).display(), "FF");
    let mut actions = hex_actions(BitWidth::Byte, "F");
    actions.extend([
        ProgrammerAction::Digit(0),
        ProgrammerAction::BitNor,
        ProgrammerAction::Digit(15),
        ProgrammerAction::Digit(0),
        ProgrammerAction::Equals,
    ]);
    assert_eq!(run(&actions).display(), "F");

    let mut actions = hex_actions(BitWidth::Byte, "F0");
    actions.extend([
        ProgrammerAction::BitNand,
        ProgrammerAction::Digit(15),
        ProgrammerAction::Digit(15),
        ProgrammerAction::BitOr,
        ProgrammerAction::Digit(15),
        ProgrammerAction::Equals,
    ]);
    assert_eq!(run(&actions).display(), "F");
    let mut actions = hex_actions(BitWidth::Byte, "F");
    actions.extend([
        ProgrammerAction::BitNor,
        ProgrammerAction::Digit(15),
        ProgrammerAction::Digit(0),
        ProgrammerAction::BitAnd,
        ProgrammerAction::Digit(15),
        ProgrammerAction::Equals,
    ]);
    assert_eq!(run(&actions).display(), "F0");
}

#[test]
fn shift_counts_at_or_above_width_error_in_arithmetic_and_logical_modes() {
    for mode in [ShiftMode::Arithmetic, ShiftMode::Logical] {
        let mut calc = run(&hex_actions(BitWidth::Byte, "80"));
        calc.handle(ProgrammerAction::SetShiftMode(mode));
        calc.handle(ProgrammerAction::ShiftRight);
        calc.handle(ProgrammerAction::Digit(8));
        calc.handle(ProgrammerAction::Equals);
        assert_eq!(calc.error(), Some(CalcError::UndefinedResult), "{mode:?}");
        assert_eq!(calc.display(), "Result is undefined");
    }
    let mut left = run(&hex_actions(BitWidth::Byte, "1"));
    left.handle(ProgrammerAction::ShiftLeft);
    left.handle(ProgrammerAction::Digit(8));
    left.handle(ProgrammerAction::Equals);
    assert_eq!(left.error(), Some(CalcError::UndefinedResult));
    let mut negative = run(&hex_actions(BitWidth::Byte, "1"));
    negative.handle(ProgrammerAction::ShiftLeft);
    negative.handle(ProgrammerAction::Digit(1));
    negative.handle(ProgrammerAction::ToggleSign);
    negative.handle(ProgrammerAction::Equals);
    assert_eq!(negative.error(), Some(CalcError::UndefinedResult));

    let mut valid = run(&hex_actions(BitWidth::Byte, "80"));
    valid.handle(ProgrammerAction::SetShiftMode(ShiftMode::Logical));
    valid.handle(ProgrammerAction::ShiftRight);
    valid.handle(ProgrammerAction::Digit(7));
    valid.handle(ProgrammerAction::Equals);
    assert_eq!(valid.display(), "1");
    assert_eq!(valid.error(), None);
}

#[test]
fn opening_paren_after_value_inserts_implicit_multiplication() {
    let calc = run(&[
        ProgrammerAction::Digit(2),
        ProgrammerAction::OpenParen,
        ProgrammerAction::Digit(3),
        ProgrammerAction::Add,
        ProgrammerAction::Digit(4),
        ProgrammerAction::CloseParen,
        ProgrammerAction::Equals,
    ]);
    assert_eq!(calc.display(), "14");
    assert_eq!(calc.expression(), "2 × (3 + 4) =");

    let calc = run(&[
        ProgrammerAction::OpenParen,
        ProgrammerAction::Digit(2),
        ProgrammerAction::Add,
        ProgrammerAction::Digit(3),
        ProgrammerAction::CloseParen,
        ProgrammerAction::OpenParen,
        ProgrammerAction::Digit(4),
        ProgrammerAction::CloseParen,
        ProgrammerAction::Equals,
    ]);
    assert_eq!(calc.display(), "20");
    assert_eq!(calc.expression(), "(2 + 3) × (4) =");

    let calc = run(&[
        ProgrammerAction::Digit(2),
        ProgrammerAction::Add,
        ProgrammerAction::Digit(3),
        ProgrammerAction::Equals,
        ProgrammerAction::OpenParen,
        ProgrammerAction::Digit(4),
        ProgrammerAction::CloseParen,
        ProgrammerAction::Equals,
    ]);
    assert_eq!(calc.display(), "20");
    assert_eq!(calc.expression(), "5 × (4) =");
}

#[test]
fn equals_auto_closes_open_parentheses() {
    let calc = run(&[
        ProgrammerAction::OpenParen,
        ProgrammerAction::Digit(2),
        ProgrammerAction::Add,
        ProgrammerAction::Digit(3),
        ProgrammerAction::Equals,
    ]);
    assert_eq!(calc.display(), "5");
    assert_eq!(calc.expression(), "(2 + 3) =");
    assert_eq!(calc.error(), None);

    let calc = run(&[
        ProgrammerAction::OpenParen,
        ProgrammerAction::OpenParen,
        ProgrammerAction::Digit(1),
        ProgrammerAction::Add,
        ProgrammerAction::Digit(2),
        ProgrammerAction::Equals,
    ]);
    assert_eq!(calc.display(), "3");
    assert_eq!(calc.expression(), "((1 + 2)) =");

    let calc = run(&[
        ProgrammerAction::OpenParen,
        ProgrammerAction::Digit(2),
        ProgrammerAction::Add,
        ProgrammerAction::Digit(3),
        ProgrammerAction::CloseParen,
        ProgrammerAction::OpenParen,
        ProgrammerAction::Digit(4),
        ProgrammerAction::Add,
        ProgrammerAction::Digit(1),
        ProgrammerAction::Equals,
    ]);
    assert_eq!(calc.display(), "25");
    assert_eq!(calc.expression(), "(2 + 3) × (4 + 1) =");
}

#[test]
fn operator_followed_by_equals_repeats_with_current_value() {
    let calc = run(&[
        ProgrammerAction::Digit(5),
        ProgrammerAction::Add,
        ProgrammerAction::Equals,
    ]);
    assert_eq!(calc.display(), "10");
    assert_eq!(calc.expression(), "5 + 5 =");
    let repeated = run_with(calc, &[ProgrammerAction::Equals]);
    assert_eq!(repeated.display(), "15");
    assert_eq!(repeated.expression(), "10 + 5 =");

    for (op, expected) in [
        (ProgrammerAction::Subtract, "0"),
        (ProgrammerAction::Multiply, "25"),
        (ProgrammerAction::Divide, "1"),
        (ProgrammerAction::Modulo, "0"),
    ] {
        let calc = run(&[ProgrammerAction::Digit(5), op, ProgrammerAction::Equals]);
        assert_eq!(calc.display(), expected, "{op:?}");
    }
    let calc = run(&[
        ProgrammerAction::Digit(5),
        ProgrammerAction::Subtract,
        ProgrammerAction::Digit(3),
        ProgrammerAction::Equals,
    ]);
    assert_eq!(calc.display(), "2");
    let calc = run(&[
        ProgrammerAction::Digit(5),
        ProgrammerAction::Subtract,
        ProgrammerAction::Digit(3),
        ProgrammerAction::Equals,
        ProgrammerAction::Add,
        ProgrammerAction::Equals,
    ]);
    assert_eq!(calc.display(), "4");
    assert_eq!(calc.expression(), "2 + 2 =");
}

#[test]
fn radix_formatting_groups_digits_and_pads_binary_nibbles() {
    let mut calc = Programmer::new();
    for action in [
        ProgrammerAction::SetWidth(BitWidth::Byte),
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::Digit(3),
        ProgrammerAction::Digit(15),
    ] {
        calc.handle(action);
    }
    assert_eq!(calc.display_rows()[3], (Base::Bin, "0011 1111".to_string()));
    assert_eq!(calc.copy_text(), "3F");
    calc.handle(ProgrammerAction::SetBase(Base::Bin));
    assert_eq!(calc.display(), "0011 1111");
    assert_eq!(calc.copy_text(), "111111");

    let mut calc = Programmer::new();
    for action in [
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::Digit(0),
        ProgrammerAction::Subtract,
        ProgrammerAction::Digit(1),
        ProgrammerAction::Equals,
    ] {
        calc.handle(action);
    }
    assert_eq!(calc.display(), "FFFF FFFF FFFF FFFF");
    calc.handle(ProgrammerAction::SetBase(Base::Oct));
    assert_eq!(calc.display(), "1 777 777 777 777 777 777 777");
    let mut calc = Programmer::new();
    for action in [
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::Digit(1),
        ProgrammerAction::Digit(2),
        ProgrammerAction::Digit(3),
        ProgrammerAction::Digit(4),
        ProgrammerAction::Digit(5),
        ProgrammerAction::Digit(6),
        ProgrammerAction::Digit(7),
        ProgrammerAction::Digit(8),
    ] {
        calc.handle(action);
    }
    assert_eq!(calc.display(), "1234 5678");
    let mut calc = Programmer::new();
    for action in "1234567".chars() {
        calc.handle(ProgrammerAction::Digit(ch_to_digit(action)));
    }
    assert_eq!(calc.display(), "1,234,567");
    assert_eq!(calc.copy_text(), "1234567");
}

fn ch_to_digit(ch: char) -> u8 {
    ch.to_digit(10).expect("digit") as u8
}

#[test]
fn grouping_disabled_keeps_radix_digits_ungrouped_but_pads_binary() {
    let mut calc = plain();
    calc.handle(ProgrammerAction::SetBase(Base::Hex));
    calc.handle(ProgrammerAction::Digit(2));
    calc.handle(ProgrammerAction::Digit(15));
    assert_eq!(calc.display_rows()[3], (Base::Bin, "00101111".to_string()));
    assert_eq!(calc.display_rows()[0], (Base::Hex, "2F".to_string()));
}

#[test]
fn unary_rotate_by_one_updates_value_and_carry() {
    let mut calc = run(&hex_actions(BitWidth::Byte, "81"));
    calc.handle(ProgrammerAction::RotateLeftByOne);
    assert_eq!(calc.display(), "3");
    assert!(calc.carry());
    calc.handle(ProgrammerAction::RotateLeftByOne);
    assert_eq!(calc.display(), "6");
    assert!(!calc.carry());

    let mut calc = run(&hex_actions(BitWidth::Byte, "81"));
    calc.handle(ProgrammerAction::RotateRightByOne);
    assert_eq!(calc.display(), "C0");
    assert!(calc.carry());
    calc.handle(ProgrammerAction::RotateRightByOne);
    assert_eq!(calc.display(), "60");
    assert!(!calc.carry());

    let mut actions = vec![ProgrammerAction::SetBase(Base::Hex)];
    actions.extend(
        "8000000000000000"
            .chars()
            .map(|ch| ProgrammerAction::Digit(ch.to_digit(16).expect("hex") as u8)),
    );
    actions.push(ProgrammerAction::RotateLeftByOne);
    let calc = run(&actions);
    assert_eq!(calc.display(), "1");
    assert!(calc.carry());

    let mut calc = run(&[
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::Digit(2),
        ProgrammerAction::Add,
        ProgrammerAction::Digit(1),
        ProgrammerAction::Equals,
    ]);
    calc.handle(ProgrammerAction::RotateLeftByOne);
    assert_eq!(calc.display(), "6");
    assert_eq!(calc.expression(), "6 =");
}

#[test]
fn copy_text_is_raw_and_error_rows_are_blank() {
    let mut calc = Programmer::new();
    for action in [
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::Digit(10),
        ProgrammerAction::Digit(11),
        ProgrammerAction::Digit(12),
        ProgrammerAction::Digit(13),
    ] {
        calc.handle(action);
    }
    assert_eq!(calc.display(), "ABCD");
    assert_eq!(calc.copy_text(), "ABCD");
    calc.handle(ProgrammerAction::Add);
    calc.handle(ProgrammerAction::Digit(1));
    calc.handle(ProgrammerAction::Equals);
    calc.handle(ProgrammerAction::Divide);
    calc.handle(ProgrammerAction::Digit(0));
    calc.handle(ProgrammerAction::Equals);
    assert!(calc.error().is_some());
    assert_eq!(
        calc.display_rows().map(|(_, value)| value),
        std::array::from_fn::<String, 4, _>(|_| String::new())
    );
    assert_eq!(calc.display(), "Cannot divide by zero");
}
