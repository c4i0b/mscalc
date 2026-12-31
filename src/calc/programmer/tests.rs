use super::*;

fn plain() -> Programmer {
    Programmer::with_format(FormatOptions {
        grouping: false,
        ..FormatOptions::default()
    })
}

fn run(actions: &[ProgrammerAction]) -> Programmer {
    let mut calc = plain();
    actions.iter().for_each(|&action| calc.handle(action));
    calc
}

fn then(mut calc: Programmer, actions: &[ProgrammerAction]) -> Programmer {
    actions.iter().for_each(|&action| calc.handle(action));
    calc
}

fn signed(calc: &Programmer) -> String {
    then(calc.clone(), &[ProgrammerAction::SetBase(Base::Dec)]).display()
}

#[test]
fn width_change_sign_extends_negative_values_and_preserves_positive() {
    let byte_minus_one = run(&[
        ProgrammerAction::SetWidth(BitWidth::Byte),
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::Digit(15),
        ProgrammerAction::Digit(15),
    ]);
    assert_eq!(byte_minus_one.display(), "FF");
    assert_eq!(signed(&byte_minus_one), "-1");

    let word = then(
        byte_minus_one.clone(),
        &[ProgrammerAction::SetWidth(BitWidth::Word)],
    );
    assert_eq!(word.display(), "FFFF");
    assert_eq!(signed(&word), "-1");
    let dword = then(word.clone(), &[ProgrammerAction::SetWidth(BitWidth::Dword)]);
    assert_eq!(dword.display(), "FFFFFFFF");
    assert_eq!(signed(&dword), "-1");
    let qword = then(
        dword.clone(),
        &[ProgrammerAction::SetWidth(BitWidth::Qword)],
    );
    assert_eq!(qword.display(), "FFFFFFFFFFFFFFFF");
    assert_eq!(signed(&qword), "-1");

    let oct = then(qword.clone(), &[ProgrammerAction::SetBase(Base::Oct)]);
    assert_eq!(oct.display(), "1777777777777777777777");
    let bin = then(qword, &[ProgrammerAction::SetBase(Base::Bin)]);
    assert_eq!(bin.display(), "1".repeat(64));

    let positive = run(&[
        ProgrammerAction::SetWidth(BitWidth::Byte),
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::Digit(7),
        ProgrammerAction::Digit(15),
    ]);
    let widened = then(positive, &[ProgrammerAction::SetWidth(BitWidth::Word)]);
    assert_eq!(widened.display(), "7F");
    assert_eq!(signed(&widened), "127");
}

#[test]
fn narrowing_truncates_current_value_and_expression_tokens() {
    let word = run(&[
        ProgrammerAction::SetWidth(BitWidth::Word),
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::Digit(1),
        ProgrammerAction::Digit(2),
        ProgrammerAction::Digit(3),
        ProgrammerAction::Digit(4),
    ]);
    let narrow = then(word, &[ProgrammerAction::SetWidth(BitWidth::Byte)]);
    assert_eq!(narrow.display(), "34");

    let negative = run(&[
        ProgrammerAction::SetWidth(BitWidth::Word),
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::Digit(15),
        ProgrammerAction::Digit(15),
        ProgrammerAction::Digit(15),
        ProgrammerAction::Digit(15),
    ]);
    assert_eq!(negative.display(), "FFFF");
    assert_eq!(signed(&negative), "-1");
    let dword = then(negative, &[ProgrammerAction::SetWidth(BitWidth::Dword)]);
    assert_eq!(dword.display(), "FFFFFFFF");
    assert_eq!(signed(&dword), "-1");

    let expression = run(&[
        ProgrammerAction::SetWidth(BitWidth::Byte),
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::Digit(15),
        ProgrammerAction::Digit(15),
        ProgrammerAction::Add,
    ]);
    let widened = then(expression, &[ProgrammerAction::SetWidth(BitWidth::Word)]);
    assert_eq!(widened.expression(), "FFFF +");
}

#[test]
fn repeated_equals_repeats_last_arithmetic_operation() {
    let calc = run(&[
        ProgrammerAction::Digit(2),
        ProgrammerAction::Add,
        ProgrammerAction::Digit(3),
        ProgrammerAction::Equals,
    ]);
    assert_eq!(calc.display(), "5");
    let repeated = then(calc, &[ProgrammerAction::Equals]);
    assert_eq!(repeated.display(), "8");
    assert_eq!(repeated.expression(), "5 + 3 =");
    let third = then(repeated, &[ProgrammerAction::Equals]);
    assert_eq!(third.display(), "11");
    assert_eq!(third.expression(), "8 + 3 =");

    let calc = run(&[
        ProgrammerAction::Digit(1),
        ProgrammerAction::Digit(0),
        ProgrammerAction::Subtract,
        ProgrammerAction::Digit(3),
        ProgrammerAction::Equals,
    ]);
    let repeated = then(calc, &[ProgrammerAction::Equals]);
    assert_eq!(repeated.display(), "4");
    assert_eq!(repeated.expression(), "7 - 3 =");
    let repeated = then(repeated, &[ProgrammerAction::Equals]);
    assert_eq!(repeated.display(), "1");
    assert_eq!(repeated.expression(), "4 - 3 =");

    let calc = run(&[
        ProgrammerAction::Digit(1),
        ProgrammerAction::Digit(6),
        ProgrammerAction::Divide,
        ProgrammerAction::Digit(2),
        ProgrammerAction::Equals,
    ]);
    let repeated = then(calc, &[ProgrammerAction::Equals]);
    assert_eq!(repeated.display(), "4");
    assert_eq!(repeated.expression(), "8 ÷ 2 =");

    let calc = run(&[
        ProgrammerAction::Digit(2),
        ProgrammerAction::Add,
        ProgrammerAction::Digit(3),
        ProgrammerAction::Multiply,
        ProgrammerAction::Digit(4),
        ProgrammerAction::Equals,
    ]);
    assert_eq!(calc.display(), "14");
    let repeated = then(calc, &[ProgrammerAction::Equals]);
    assert_eq!(repeated.display(), "56");
    assert_eq!(repeated.expression(), "14 × 4 =");
}

#[test]
fn repeated_equals_wraps_at_current_width() {
    let calc = run(&[
        ProgrammerAction::SetWidth(BitWidth::Byte),
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::Digit(6),
        ProgrammerAction::Digit(4),
        ProgrammerAction::Multiply,
        ProgrammerAction::Digit(2),
        ProgrammerAction::Equals,
    ]);
    assert_eq!(calc.display(), "C8");
    let repeated = then(calc, &[ProgrammerAction::Equals]);
    assert_eq!(repeated.display(), "90");
    assert_eq!(signed(&repeated), "-112");
}

#[test]
fn repeated_equals_repeats_bitwise_and_shift_operations() {
    let or = run(&[
        ProgrammerAction::Digit(1),
        ProgrammerAction::BitOr,
        ProgrammerAction::Digit(2),
        ProgrammerAction::Equals,
    ]);
    let repeated = then(or, &[ProgrammerAction::Equals]);
    assert_eq!(repeated.display(), "3");
    assert_eq!(repeated.expression(), "3 | 2 =");

    let xor = run(&[
        ProgrammerAction::Digit(1),
        ProgrammerAction::BitXor,
        ProgrammerAction::Digit(3),
        ProgrammerAction::Equals,
    ]);
    let repeated = then(xor, &[ProgrammerAction::Equals]);
    assert_eq!(repeated.display(), "1");
    assert_eq!(repeated.expression(), "2 ^ 3 =");

    let and = run(&[
        ProgrammerAction::Digit(5),
        ProgrammerAction::BitAnd,
        ProgrammerAction::Digit(3),
        ProgrammerAction::Equals,
    ]);
    assert_eq!(then(and, &[ProgrammerAction::Equals]).display(), "1");

    let modulo = run(&[
        ProgrammerAction::Digit(1),
        ProgrammerAction::Digit(7),
        ProgrammerAction::Modulo,
        ProgrammerAction::Digit(5),
        ProgrammerAction::Equals,
    ]);
    let repeated = then(modulo, &[ProgrammerAction::Equals]);
    assert_eq!(repeated.display(), "2");
    assert_eq!(repeated.expression(), "2 mod 5 =");

    let left = run(&[
        ProgrammerAction::Digit(1),
        ProgrammerAction::ShiftLeft,
        ProgrammerAction::Digit(2),
        ProgrammerAction::Equals,
    ]);
    let repeated = then(left, &[ProgrammerAction::Equals]);
    assert_eq!(repeated.display(), "16");
    assert_eq!(repeated.expression(), "4 << 2 =");

    let right = run(&[
        ProgrammerAction::Digit(1),
        ProgrammerAction::Digit(6),
        ProgrammerAction::ShiftRight,
        ProgrammerAction::Digit(1),
        ProgrammerAction::Equals,
    ]);
    let repeated = then(right, &[ProgrammerAction::Equals]);
    assert_eq!(repeated.display(), "4");
    assert_eq!(repeated.expression(), "8 >> 1 =");

    let arithmetic = run(&[
        ProgrammerAction::SetWidth(BitWidth::Byte),
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::Digit(8),
        ProgrammerAction::Digit(0),
        ProgrammerAction::ShiftRight,
        ProgrammerAction::Digit(1),
        ProgrammerAction::Equals,
    ]);
    assert_eq!(arithmetic.display(), "C0");
    let repeated = then(arithmetic, &[ProgrammerAction::Equals]);
    assert_eq!(repeated.display(), "E0");
    assert_eq!(repeated.expression(), "C0 >> 1 =");
}

#[test]
fn toggle_sign_after_equals_updates_result_and_expression() {
    let calc = run(&[
        ProgrammerAction::Digit(2),
        ProgrammerAction::Add,
        ProgrammerAction::Digit(3),
        ProgrammerAction::Equals,
    ]);
    let toggled = then(calc, &[ProgrammerAction::ToggleSign]);
    assert_eq!(toggled.display(), "-5");
    assert_eq!(toggled.expression(), "-5 =");
    let restored = then(toggled, &[ProgrammerAction::ToggleSign]);
    assert_eq!(restored.display(), "5");
    assert_eq!(restored.expression(), "5 =");

    let hex = run(&[
        ProgrammerAction::Digit(2),
        ProgrammerAction::Add,
        ProgrammerAction::Digit(3),
        ProgrammerAction::Equals,
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::ToggleSign,
    ]);
    assert_eq!(hex.display(), "FFFFFFFFFFFFFFFB");
    assert_eq!(hex.expression(), "FFFFFFFFFFFFFFFB =");
    let bin = then(hex, &[ProgrammerAction::SetBase(Base::Bin)]);
    assert_eq!(bin.display(), format!("{}{}", "1".repeat(61), "011"));
    assert_eq!(bin.expression(), format!("{} =", bin.display()));

    let byte = run(&[
        ProgrammerAction::SetWidth(BitWidth::Byte),
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::Digit(2),
        ProgrammerAction::Add,
        ProgrammerAction::Digit(3),
        ProgrammerAction::Equals,
        ProgrammerAction::ToggleSign,
    ]);
    assert_eq!(byte.display(), "FB");
    assert_eq!(signed(&byte), "-5");
    assert_eq!(byte.expression(), "FB =");
    let widened = then(byte, &[ProgrammerAction::SetWidth(BitWidth::Word)]);
    assert_eq!(widened.display(), "FFFB");
    assert_eq!(signed(&widened), "-5");
    assert_eq!(widened.expression(), "FFFB =");

    let chained = run(&[
        ProgrammerAction::Digit(2),
        ProgrammerAction::Add,
        ProgrammerAction::Digit(2),
        ProgrammerAction::Equals,
        ProgrammerAction::ToggleSign,
        ProgrammerAction::Subtract,
        ProgrammerAction::Digit(4),
        ProgrammerAction::Equals,
    ]);
    assert_eq!(chained.display(), "-8");
    assert_eq!(chained.expression(), "-4 - 4 =");

    let zero = run(&[
        ProgrammerAction::Digit(2),
        ProgrammerAction::Subtract,
        ProgrammerAction::Digit(2),
        ProgrammerAction::Equals,
        ProgrammerAction::ToggleSign,
    ]);
    assert_eq!(zero.display(), "0");
    assert_eq!(zero.expression(), "2 - 2 =");
}

#[test]
fn toggle_sign_after_equals_preserves_repeat_operation() {
    let calc = run(&[
        ProgrammerAction::Digit(2),
        ProgrammerAction::Add,
        ProgrammerAction::Digit(3),
        ProgrammerAction::Equals,
        ProgrammerAction::ToggleSign,
        ProgrammerAction::Equals,
    ]);
    assert_eq!(calc.display(), "-2");
    assert_eq!(calc.expression(), "-5 + 3 =");
}

#[test]
fn divide_modulo_overflow_and_sign_edges() {
    assert_eq!(
        run(&[
            ProgrammerAction::SetWidth(BitWidth::Byte),
            ProgrammerAction::SetBase(Base::Hex),
            ProgrammerAction::Digit(8),
            ProgrammerAction::Digit(0),
            ProgrammerAction::Divide,
            ProgrammerAction::Digit(1),
            ProgrammerAction::ToggleSign,
            ProgrammerAction::Equals,
        ])
        .error(),
        Some(CalcError::Overflow)
    );
    assert_eq!(
        run(&[
            ProgrammerAction::SetWidth(BitWidth::Byte),
            ProgrammerAction::SetBase(Base::Hex),
            ProgrammerAction::Digit(8),
            ProgrammerAction::Digit(0),
            ProgrammerAction::Modulo,
            ProgrammerAction::Digit(1),
            ProgrammerAction::ToggleSign,
            ProgrammerAction::Equals,
        ])
        .display(),
        "0"
    );
    assert_eq!(
        run(&[
            ProgrammerAction::Digit(7),
            ProgrammerAction::ToggleSign,
            ProgrammerAction::Modulo,
            ProgrammerAction::Digit(3),
            ProgrammerAction::ToggleSign,
            ProgrammerAction::Equals,
        ])
        .display(),
        "-1"
    );
    assert_eq!(
        run(&[
            ProgrammerAction::Digit(7),
            ProgrammerAction::Divide,
            ProgrammerAction::Digit(2),
            ProgrammerAction::ToggleSign,
            ProgrammerAction::Equals,
        ])
        .display(),
        "-3"
    );
    assert_eq!(
        run(&[
            ProgrammerAction::Digit(7),
            ProgrammerAction::ToggleSign,
            ProgrammerAction::Divide,
            ProgrammerAction::Digit(2),
            ProgrammerAction::ToggleSign,
            ProgrammerAction::Equals,
        ])
        .display(),
        "3"
    );
}

#[test]
fn shift_edges_and_toggle_sign_minimum() {
    let byte = |actions: &[ProgrammerAction]| {
        let mut all = vec![
            ProgrammerAction::SetWidth(BitWidth::Byte),
            ProgrammerAction::SetBase(Base::Hex),
        ];
        all.extend_from_slice(actions);
        run(&all)
    };
    assert_eq!(
        byte(&[
            ProgrammerAction::Digit(8),
            ProgrammerAction::Digit(0),
            ProgrammerAction::ShiftRight,
            ProgrammerAction::Digit(8),
            ProgrammerAction::Equals,
        ])
        .error(),
        Some(CalcError::UndefinedResult)
    );
    assert_eq!(
        byte(&[
            ProgrammerAction::Digit(7),
            ProgrammerAction::Digit(15),
            ProgrammerAction::ShiftRight,
            ProgrammerAction::Digit(8),
            ProgrammerAction::Equals,
        ])
        .error(),
        Some(CalcError::UndefinedResult)
    );
    assert_eq!(
        byte(&[
            ProgrammerAction::Digit(1),
            ProgrammerAction::ShiftLeft,
            ProgrammerAction::Digit(1),
            ProgrammerAction::ToggleSign,
            ProgrammerAction::Equals,
        ])
        .error(),
        Some(CalcError::UndefinedResult)
    );
    let min = byte(&[
        ProgrammerAction::Digit(8),
        ProgrammerAction::Digit(0),
        ProgrammerAction::ToggleSign,
    ]);
    assert_eq!(min.display(), "80");
    assert_eq!(signed(&min), "-128");
}

#[test]
fn display_rows_show_every_base_with_width_masking() {
    let hex = run(&[
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::Digit(2),
        ProgrammerAction::Digit(15),
    ]);
    assert_eq!(
        hex.display_rows(),
        [
            (Base::Hex, "2F".to_string()),
            (Base::Dec, "47".to_string()),
            (Base::Oct, "57".to_string()),
            (Base::Bin, "00101111".to_string()),
        ]
    );
    let byte = run(&[
        ProgrammerAction::SetWidth(BitWidth::Byte),
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::Digit(15),
        ProgrammerAction::Digit(15),
    ]);
    assert_eq!(byte.display_rows()[0], (Base::Hex, "FF".to_string()));
    assert_eq!(byte.display_rows()[1], (Base::Dec, "-1".to_string()));
    let pending = run(&[ProgrammerAction::Digit(2), ProgrammerAction::Add]);
    assert_eq!(pending.display_rows()[1], (Base::Dec, "2".to_string()));
    let typing = then(pending, &[ProgrammerAction::Digit(3)]);
    assert_eq!(typing.display_rows()[1], (Base::Dec, "3".to_string()));
    let result = then(typing, &[ProgrammerAction::Equals]);
    assert_eq!(result.display_rows()[1], (Base::Dec, "5".to_string()));
    let error = run(&[
        ProgrammerAction::Digit(1),
        ProgrammerAction::Divide,
        ProgrammerAction::Digit(0),
        ProgrammerAction::Equals,
    ]);
    assert_eq!(error.display_rows()[1], (Base::Dec, String::new()));
    assert_eq!(error.display_rows()[0], (Base::Hex, String::new()));
}
