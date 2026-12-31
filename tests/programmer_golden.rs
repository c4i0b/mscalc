use mscalc::calc::ProgrammerAction as A;
use mscalc::calc::ProgrammerAction::*;
use mscalc::calc::format::FormatOptions;
use mscalc::calc::{Base, BitWidth, CalcError, Programmer, programmer::ShiftMode};
macro_rules! script {
    (@parse $out:ident, $text:literal) => {
        $out.extend(number($text));
    };
    (@parse $out:ident, $text:literal, $($rest:tt)+) => {
        $out.extend(number($text));
        script!(@parse $out, $($rest)+);
    };
    (@parse $out:ident, $action:expr) => {
        $out.push($action);
    };
    (@parse $out:ident, $action:expr, $($rest:tt)+) => {
        $out.push($action);
        script!(@parse $out, $($rest)+);
    };
    ($($items:tt)+) => {{
        let mut actions: Vec<A> = Vec::new();
        script!(@parse actions, $($items)+);
        actions
    }};
}
fn number(text: &str) -> Vec<A> {
    text.chars()
        .map(|ch| match ch {
            '0'..='9' => Digit(ch as u8 - b'0'),
            'a'..='f' => Digit(ch as u8 - b'a' + 10),
            'A'..='F' => Digit(ch as u8 - b'A' + 10),
            _ => panic!("unsupported digit {ch}"),
        })
        .collect()
}
fn plain() -> Programmer {
    Programmer::with_format(FormatOptions {
        grouping: false,
        ..FormatOptions::default()
    })
}
fn run(actions: &[A]) -> Programmer {
    let mut calc = plain();
    for action in actions {
        calc.handle(*action);
    }
    calc
}
fn then(mut calc: Programmer, actions: &[A]) -> Programmer {
    for action in actions {
        calc.handle(*action);
    }
    calc
}
#[test]
fn starts_at_zero_in_decimal_qword() {
    let calc = plain();
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.expression(), "");
    assert_eq!(calc.error(), None);
    assert_eq!(calc.base(), Base::Dec);
    assert_eq!(calc.width(), BitWidth::Qword);
    assert_eq!(Base::Dec.radix(), 10);
    assert_eq!(Base::Hex.label(), "HEX");
    assert_eq!(BitWidth::Qword.mask(), u64::MAX);
}
#[test]
fn base_conversion_and_switching() {
    let calc = run(&script!["255"]);
    assert_eq!(calc.display(), "255");
    let calc = then(calc, &[SetBase(Base::Hex)]);
    assert_eq!(calc.display(), "FF");
    let calc = then(calc, &[SetBase(Base::Oct)]);
    assert_eq!(calc.display(), "377");
    let calc = then(calc, &[SetBase(Base::Bin)]);
    assert_eq!(calc.display(), "11111111");
    let calc = then(calc, &[SetBase(Base::Dec)]);
    assert_eq!(calc.display(), "255");
    let calc = run(&script![SetBase(Base::Hex), "ABCDEF"]);
    assert_eq!(calc.display(), "ABCDEF");
    let calc = then(calc, &[SetBase(Base::Dec)]);
    assert_eq!(calc.display(), "11259375");
    let calc = run(&script![SetBase(Base::Hex), "2", Digit(15)]);
    assert_eq!(calc.display(), "2F");
    let calc = then(calc, &[SetBase(Base::Dec)]);
    assert_eq!(calc.display(), "47");
}
#[test]
fn digit_entry_restrictions_per_base() {
    let bin = script![SetBase(Base::Bin), "102"];
    assert_eq!(run(&bin).display(), "0010");
    let oct = script![SetBase(Base::Oct), "789"];
    assert_eq!(run(&oct).display(), "7");
    assert_eq!(run(&script!["9A"]).display(), "9");
    let hex = script![SetBase(Base::Hex), "F0", Digit(16)];
    let calc = run(&hex);
    assert_eq!(calc.display(), "F0");
}
#[test]
fn arithmetic_operations_and_precedence() {
    let calc = run(&script!["12", Add, "30", Equals]);
    assert_eq!(calc.display(), "42");
    assert_eq!(calc.expression(), "12 + 30 =");
    assert_eq!(run(&script!["7", Subtract, "2", Equals]).display(), "5");
    assert_eq!(run(&script!["6", Multiply, "7", Equals]).display(), "42");
    assert_eq!(run(&script!["7", Divide, "2", Equals]).display(), "3");
    let calc = run(&script!["2", Add, "3", Multiply, "4", Equals]);
    assert_eq!(calc.display(), "14");
    assert_eq!(calc.expression(), "2 + 3 × 4 =");
    let calc = run(&script![
        OpenParen, "2", Add, "3", CloseParen, Multiply, "4", Equals
    ]);
    assert_eq!(calc.display(), "20");
    assert_eq!(calc.expression(), "(2 + 3) × 4 =");
    let calc = run(&script![
        OpenParen, OpenParen, "1", Add, "2", CloseParen, Multiply, OpenParen, "3", Add, "4",
        CloseParen, CloseParen, Equals
    ]);
    assert_eq!(calc.display(), "21");
    assert_eq!(calc.expression(), "((1 + 2) × (3 + 4)) =");
}
#[test]
fn shift_precedence_matches_additive_operators() {
    let calc = run(&script!["2", Add, "3", ShiftLeft, "1", Equals]);
    assert_eq!(calc.display(), "10");
    assert_eq!(calc.expression(), "2 + 3 << 1 =");
    let calc = run(&script!["1", ShiftLeft, "2", Add, "1", Equals]);
    assert_eq!(calc.display(), "8");
    assert_eq!(calc.expression(), "1 << 2 + 1 =");
}
#[test]
fn chained_operations_equals_and_result_chaining() {
    let calc = run(&script!["2", Add, "3", Subtract, "5", Equals]);
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.expression(), "2 + 3 - 5 =");
    let calc = run(&script!["1", Add, "2", Add, "3", Equals]);
    assert_eq!(calc.display(), "6");
    assert_eq!(calc.expression(), "1 + 2 + 3 =");
    let calc = run(&script!["5", Add, Multiply, "2", Equals]);
    assert_eq!(calc.display(), "10");
    assert_eq!(calc.expression(), "5 × 2 =");
    let calc = run(&script!["5", Add, Equals]);
    assert_eq!(calc.display(), "10");
    assert_eq!(calc.expression(), "5 + 5 =");
    let calc = run(&[Equals]);
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.expression(), "0 =");
    let calc = run(&script!["2", Add, "3", Equals, Equals]);
    assert_eq!(calc.display(), "8");
    assert_eq!(calc.expression(), "5 + 3 =");
    let calc = then(calc, &script![Multiply, "4", Equals]);
    assert_eq!(calc.display(), "32");
    assert_eq!(calc.expression(), "8 × 4 =");
    let calc = then(calc, &script!["7"]);
    assert_eq!(calc.display(), "7");
    assert_eq!(calc.expression(), "");
    let calc = then(calc, &[Equals]);
    assert_eq!(calc.display(), "7");
    assert_eq!(calc.expression(), "7 =");
}
#[test]
fn negative_values_and_two_complement_display() {
    let calc = run(&script!["0", Subtract, "1", Equals]);
    assert_eq!(calc.display(), "-1");
    assert_eq!(calc.expression(), "0 - 1 =");
    let calc = then(calc, &[SetBase(Base::Hex)]);
    assert_eq!(calc.display(), "FFFFFFFFFFFFFFFF");
    let calc = then(calc, &[SetBase(Base::Oct)]);
    assert_eq!(calc.display(), "1777777777777777777777");
    let calc = then(calc, &[SetBase(Base::Bin)]);
    assert_eq!(calc.display(), "1".repeat(64));
    let calc = then(calc, &[SetBase(Base::Dec)]);
    assert_eq!(calc.display(), "-1");
    let calc = run(&script!["5", ToggleSign]);
    assert_eq!(calc.display(), "-5");
    let calc = then(calc, &[SetBase(Base::Hex)]);
    assert_eq!(calc.display(), "FFFFFFFFFFFFFFFB");
    let calc = then(calc, &[SetBase(Base::Dec)]);
    assert_eq!(calc.display(), "-5");
    let calc = then(calc, &[ToggleSign]);
    assert_eq!(calc.display(), "5");
    let calc = run(&script![
        SetWidth(BitWidth::Byte),
        "0",
        Subtract,
        "1",
        Equals
    ]);
    assert_eq!(calc.display(), "-1");
    let calc = then(calc, &[SetBase(Base::Hex)]);
    assert_eq!(calc.display(), "FF");
    let calc = then(calc, &[SetBase(Base::Oct)]);
    assert_eq!(calc.display(), "377");
    let calc = then(calc, &[SetBase(Base::Bin)]);
    assert_eq!(calc.display(), "11111111");
}
#[test]
fn negative_division_and_modulo_truncate_toward_zero() {
    let calc = run(&script!["6", ToggleSign, Divide, "2", Equals]);
    assert_eq!(calc.display(), "-3");
    assert_eq!(calc.expression(), "-6 ÷ 2 =");
    assert_eq!(
        run(&script!["7", ToggleSign, Divide, "2", Equals]).display(),
        "-3"
    );
    let calc = run(&script!["7", ToggleSign, Modulo, "3", Equals]);
    assert_eq!(calc.display(), "-1");
    assert_eq!(calc.expression(), "-7 mod 3 =");
    let calc = run(&script!["7", Modulo, "3", ToggleSign, Equals]);
    assert_eq!(calc.display(), "1");
}
#[test]
fn bit_width_masking_and_narrowing() {
    let calc = run(&script![SetWidth(BitWidth::Byte), "127", Add, "1", Equals]);
    assert_eq!(calc.display(), "-128");
    assert_eq!(calc.expression(), "127 + 1 =");
    let calc = then(calc, &[SetBase(Base::Hex)]);
    assert_eq!(calc.display(), "80");
    let calc = run(&script![
        SetWidth(BitWidth::Byte),
        SetBase(Base::Hex),
        "FF",
        Add,
        "1",
        Equals
    ]);
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.expression(), "FF + 1 =");
    let calc = run(&script![
        SetBase(Base::Hex),
        "1FF",
        SetWidth(BitWidth::Byte)
    ]);
    assert_eq!(calc.display(), "FF");
    let calc = then(calc, &[SetBase(Base::Dec)]);
    assert_eq!(calc.display(), "-1");
    let calc = run(&script![
        SetBase(Base::Hex),
        "1FFFF",
        SetWidth(BitWidth::Word)
    ]);
    assert_eq!(calc.display(), "FFFF");
    let calc = run(&script![
        SetBase(Base::Hex),
        "1FFFFFFFF",
        SetWidth(BitWidth::Dword)
    ]);
    assert_eq!(calc.display(), "FFFFFFFF");
    let calc = run(&script![
        SetBase(Base::Hex),
        "FFFFFFFFFFFFFFFF",
        Add,
        "1",
        Equals
    ]);
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.expression(), "FFFFFFFFFFFFFFFF + 1 =");
}
#[test]
fn entry_limits_by_width_and_base() {
    assert_eq!(
        run(&script![SetWidth(BitWidth::Byte), "999"]).display(),
        "99"
    );
    let calc = run(&script![SetWidth(BitWidth::Byte), "12", ToggleSign, "8"]);
    assert_eq!(calc.display(), "-128");
    let calc = then(calc, &[Digit(0)]);
    assert_eq!(calc.display(), "-128");
    let hex = script![SetWidth(BitWidth::Byte), SetBase(Base::Hex), "FFF"];
    assert_eq!(run(&hex).display(), "FF");
    let oct = script![SetWidth(BitWidth::Byte), SetBase(Base::Oct), "3777"];
    assert_eq!(run(&oct).display(), "377");
    let bin = script![SetWidth(BitWidth::Byte), SetBase(Base::Bin), "111111111"];
    assert_eq!(run(&bin).display(), "11111111");
    let calc = run(&script!["9223372036854775807"]);
    assert_eq!(calc.display(), "9223372036854775807");
    let calc = then(calc, &[Digit(0)]);
    assert_eq!(calc.display(), "9223372036854775807");
    assert_eq!(calc.error(), None);
}
#[test]
fn bitwise_operations_and_precedence() {
    let calc = run(&script!["12", BitAnd, "10", Equals]);
    assert_eq!(calc.display(), "8");
    assert_eq!(calc.expression(), "12 & 10 =");
    assert_eq!(run(&script!["12", BitOr, "10", Equals]).display(), "14");
    assert_eq!(run(&script!["12", BitXor, "10", Equals]).display(), "6");
    assert_eq!(run(&script!["12", BitNand, "10", Equals]).display(), "-9");
    assert_eq!(run(&script!["12", BitNor, "10", Equals]).display(), "-15");
    let calc = run(&script!["5", BitNot]);
    assert_eq!(calc.display(), "-6");
    assert_eq!(calc.expression(), "~(5)");
    let calc = then(calc, &[SetBase(Base::Hex)]);
    assert_eq!(calc.display(), "FFFFFFFFFFFFFFFA");
    let calc = then(calc, &[SetBase(Base::Dec), BitNot]);
    assert_eq!(calc.display(), "5");
    assert_eq!(calc.expression(), "5");
    let calc = run(&script!["2", Add, "9", BitNot, Equals]);
    assert_eq!(calc.display(), "-8");
    assert_eq!(calc.expression(), "2 + ~(9) =");
    let calc = run(&script!["5", BitAnd, "3", BitOr, "8", Equals]);
    assert_eq!(calc.display(), "9");
    assert_eq!(calc.expression(), "5 & 3 | 8 =");
    let calc = run(&script!["1", BitOr, "2", BitXor, "3", BitAnd, "1", Equals]);
    assert_eq!(calc.display(), "3");
    assert_eq!(calc.expression(), "1 | 2 ^ 3 & 1 =");
    let calc = run(&script!["1", ToggleSign, BitAnd, "255", Equals]);
    assert_eq!(calc.display(), "255");
    let calc = run(&script![
        SetWidth(BitWidth::Byte),
        SetBase(Base::Hex),
        "0",
        BitNot
    ]);
    assert_eq!(calc.display(), "FF");
    let calc = then(calc, &[SetBase(Base::Dec)]);
    assert_eq!(calc.display(), "-1");
}
#[test]
fn shifts_are_masked_and_right_shift_is_arithmetic() {
    assert_eq!(plain().shift_mode(), ShiftMode::Arithmetic);
    let calc = run(&script!["1", ShiftLeft, "4", Equals]);
    assert_eq!(calc.display(), "16");
    assert_eq!(calc.expression(), "1 << 4 =");
    assert_eq!(run(&script!["16", ShiftRight, "2", Equals]).display(), "4");
    let calc = run(&script!["8", ToggleSign, ShiftRight, "1", Equals]);
    assert_eq!(calc.display(), "-4");
    assert_eq!(calc.expression(), "-8 >> 1 =");
    let calc = run(&script!["1", ToggleSign, ShiftRight, "1", Equals]);
    assert_eq!(calc.display(), "-1");
    let byte = |actions: Vec<A>| {
        let mut prefix = script![SetWidth(BitWidth::Byte), SetBase(Base::Hex)];
        prefix.extend(actions);
        run(&prefix)
    };
    let calc = byte(script!["80", ShiftLeft, "1", Equals]);
    assert_eq!(calc.display(), "0");
    let calc = byte(script!["80", ShiftRight, "1", Equals]);
    assert_eq!(calc.display(), "C0");
    let calc = byte(script!["FF", ShiftRight, "8", Equals]);
    assert_eq!(calc.error(), Some(CalcError::UndefinedResult));
    let calc = byte(script!["1", ShiftLeft, "8", Equals]);
    assert_eq!(calc.error(), Some(CalcError::UndefinedResult));
    assert_eq!(calc.expression(), "");
    let calc = byte(script!["7F", ShiftRight, "8", Equals]);
    assert_eq!(calc.error(), Some(CalcError::UndefinedResult));
    let calc = byte(script!["81", RotateLeft, "1", Equals]);
    assert_eq!(calc.display(), "3");
    let calc = byte(script!["81", RotateRight, "1", Equals]);
    assert_eq!(calc.display(), "C0");
}
#[test]
fn modulo_operations() {
    let calc = run(&script!["17", Modulo, "5", Equals]);
    assert_eq!(calc.display(), "2");
    assert_eq!(calc.expression(), "17 mod 5 =");
    let calc = run(&script!["2", Add, "17", Modulo, "5", Equals]);
    assert_eq!(calc.display(), "4");
    assert_eq!(calc.expression(), "2 + 17 mod 5 =");
}
#[test]
fn errors_and_recovery() {
    let calc = run(&script!["1", Divide, "0", Equals]);
    assert_eq!(calc.display(), "Cannot divide by zero");
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    assert_eq!(calc.expression(), "");
    let calc = then(calc, &script!["7"]);
    assert_eq!(calc.display(), "7");
    assert_eq!(calc.error(), None);
    assert_eq!(calc.expression(), "");
    let calc = run(&script!["5", Modulo, "0", Equals]);
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    let calc = run(&script![
        SetWidth(BitWidth::Byte),
        SetBase(Base::Hex),
        "80",
        SetBase(Base::Dec),
        Divide,
        "1",
        ToggleSign,
        Equals
    ]);
    assert_eq!(calc.display(), "Overflow");
    assert_eq!(calc.error(), Some(CalcError::Overflow));
    let calc = then(calc, &[SetBase(Base::Hex)]);
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.error(), None);
    let calc = run(&script![OpenParen, "2", Add, "3", Equals]);
    assert_eq!(calc.display(), "5");
    assert_eq!(calc.expression(), "(2 + 3) =");
    let calc = run(&script!["1", ShiftLeft, "64", Equals]);
    assert_eq!(calc.display(), "Result is undefined");
    assert_eq!(calc.error(), Some(CalcError::UndefinedResult));
    let calc = then(calc, &[Clear]);
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.error(), None);
    let calc = run(&script!["5", CloseParen]);
    assert_eq!(calc.display(), "5");
}
#[test]
fn editing_clear_entry_and_backspace() {
    let calc = run(&script!["123", Backspace]);
    assert_eq!(calc.display(), "12");
    let calc = then(calc, &script![Backspace, Backspace, Backspace]);
    assert_eq!(calc.display(), "0");
    let calc = run(&script!["123", ToggleSign, Backspace]);
    assert_eq!(calc.display(), "-12");
    let calc = then(calc, &[Backspace]);
    assert_eq!(calc.display(), "-1");
    let calc = then(calc, &[Backspace]);
    assert_eq!(calc.display(), "0");
    let calc = run(&script![SetBase(Base::Hex), "F0A", Backspace]);
    assert_eq!(calc.display(), "F0");
    let calc = run(&script![SetBase(Base::Oct), "777", Backspace]);
    assert_eq!(calc.display(), "77");
    let calc = run(&script![SetBase(Base::Bin), "1011", Backspace]);
    assert_eq!(calc.display(), "0101");
    let calc = run(&script!["12", Add, "3", ClearEntry]);
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.expression(), "12 +");
    let calc = then(calc, &script!["4", Equals]);
    assert_eq!(calc.display(), "16");
    assert_eq!(calc.expression(), "12 + 4 =");
    let calc = run(&script!["2", Add, "3", Equals, ClearEntry]);
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.expression(), "");
    let calc = run(&script!["12", Add, "3", Clear]);
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.expression(), "");
    let calc = then(calc, &script!["4", Equals]);
    assert_eq!(calc.display(), "4");
    assert_eq!(calc.expression(), "4 =");
    let calc = run(&script!["2", Add, "3", Equals, Backspace]);
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.expression(), "");
    let calc = run(&script!["5", Add, Backspace]);
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.expression(), "5 +");
    let calc = then(calc, &script!["2", Equals]);
    assert_eq!(calc.display(), "7");
    assert_eq!(calc.expression(), "5 + 2 =");
}
#[test]
fn toggle_sign_after_equals_and_zero() {
    assert_eq!(run(&script!["0", ToggleSign]).display(), "0");
    let calc = run(&script!["2", Add, "3", Equals, ToggleSign]);
    assert_eq!(calc.display(), "-5");
    assert_eq!(calc.expression(), "-5 =");
    let calc = run(&script![SetBase(Base::Hex), "5", ToggleSign]);
    assert_eq!(calc.display(), "FFFFFFFFFFFFFFFB");
    let calc = then(calc, &[SetBase(Base::Dec)]);
    assert_eq!(calc.display(), "-5");
}
#[test]
fn base_switching_rerenders_expression() {
    let calc = run(&script!["255", Add, "1", Equals]);
    assert_eq!(calc.display(), "256");
    assert_eq!(calc.expression(), "255 + 1 =");
    let calc = then(calc, &[SetBase(Base::Hex)]);
    assert_eq!(calc.display(), "100");
    assert_eq!(calc.expression(), "FF + 1 =");
    let calc = then(calc, &[SetBase(Base::Bin)]);
    assert_eq!(calc.display(), "000100000000");
    assert_eq!(calc.expression(), "11111111 + 0001 =");
}
#[test]
fn decimal_grouping_format_option() {
    let mut calc = Programmer::new();
    for action in number("1234567") {
        calc.handle(action);
    }
    calc.handle(Add);
    assert_eq!(calc.display(), "1,234,567");
    assert_eq!(calc.expression(), "1,234,567 +");
    calc.handle(SetBase(Base::Hex));
    assert_eq!(calc.display(), "12 D687");
    assert_eq!(calc.expression(), "12 D687 +");
}
#[test]
fn clear_label_switches_between_ce_and_c() {
    let calc = plain();
    assert_eq!((calc.clear_label(), calc.clear_action()), ("C", Clear));
    let typed = run(&script!["42"]);
    assert_eq!(
        (typed.clear_label(), typed.clear_action()),
        ("CE", ClearEntry)
    );
    let added = then(typed, &[Add]);
    assert_eq!((added.clear_label(), added.clear_action()), ("C", Clear));
    let pending = then(added, &script!["7"]);
    assert_eq!(
        (pending.clear_label(), pending.clear_action()),
        ("CE", ClearEntry)
    );
    let cleared = then(pending.clone(), &[Backspace, Backspace]);
    assert_eq!(cleared.clear_label(), "CE");
    let result = then(pending, &script![Equals]);
    assert_eq!((result.clear_label(), result.clear_action()), ("C", Clear));
}
