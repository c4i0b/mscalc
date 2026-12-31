use mscalc::calc::{Action, CalcError, Calculator, format::FormatOptions};
use rust_decimal::Decimal;
fn plain() -> Calculator {
    Calculator::with_format(FormatOptions {
        grouping: false,
        ..FormatOptions::default()
    })
}
fn run(actions: &[Action]) -> String {
    let mut calc = plain();
    for action in actions {
        calc.handle(*action);
    }
    calc.display()
}
fn action_from_symbol(ch: char) -> Action {
    match ch {
        '0'..='9' => Action::Digit(ch as u8 - b'0'),
        '.' => Action::Decimal,
        '+' => Action::Add,
        '-' => Action::Subtract,
        '*' => Action::Multiply,
        '/' => Action::Divide,
        '=' => Action::Equals,
        '%' => Action::Percent,
        '~' => Action::ToggleSign,
        '<' => Action::Backspace,
        'C' => Action::Clear,
        'E' => Action::ClearEntry,
        'q' => Action::SquareRoot,
        'x' => Action::Square,
        'r' => Action::Reciprocal,
        's' => Action::MemoryStore,
        'R' => Action::MemoryRecall,
        'c' => Action::MemoryClear,
        'a' => Action::MemoryAdd,
        'b' => Action::MemorySubtract,
        _ => panic!("unknown action symbol: {ch}"),
    }
}
fn press(calc: &mut Calculator, sequence: &str) {
    for ch in sequence.chars() {
        calc.handle(action_from_symbol(ch));
    }
}
fn eval(sequence: &str) -> String {
    let mut calc = plain();
    press(&mut calc, sequence);
    calc.display()
}
fn assert_cases(cases: &[(&str, &str)]) {
    for &(sequence, expected) in cases {
        assert_eq!(eval(sequence), expected, "sequence {sequence}");
    }
}
#[test]
fn starts_at_zero() {
    let calc = plain();
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.expression(), "");
    assert_eq!(calc.error(), None);
}
#[test]
fn basic_arithmetic_decimal_and_equals_repeat() {
    assert_cases(&[
        ("0.1+0.2=", "0.3"),
        ("2+3==", "8"),
        ("98-7=", "91"),
        ("6*7=", "42"),
        ("8/2=", "4"),
    ]);
}
#[test]
fn percent_follows_windows_standard_behavior() {
    assert_cases(&[
        ("50+10%=", "55"),
        ("50-10%=", "45"),
        ("50*10%=", "5"),
        ("50/10%=", "500"),
    ]);
}
#[test]
fn unary_operations_and_errors() {
    assert_cases(&[("9q5x", "25"), ("4qr", "0.5")]);
    assert_eq!(
        run(&[Action::Digit(5), Action::Exp, Action::Power, Action::Modulo]),
        "5"
    );
    let mut calc = plain();
    calc.handle(Action::Digit(8));
    calc.handle(Action::Divide);
    calc.handle(Action::Digit(0));
    calc.handle(Action::Equals);
    assert_eq!(calc.display(), "Cannot divide by zero");
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    calc.handle(Action::Digit(5));
    assert_eq!(calc.display(), "Cannot divide by zero");
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    calc.handle(Action::Decimal);
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    calc.handle(Action::ClearEntry);
    calc.handle(Action::Digit(5));
    assert_eq!(calc.display(), "5");
    assert_eq!(calc.error(), None);
    let mut negative = plain();
    negative.handle(Action::Digit(9));
    negative.handle(Action::ToggleSign);
    negative.handle(Action::SquareRoot);
    assert_eq!(negative.display(), "Invalid input");
    assert_eq!(negative.error(), Some(CalcError::InvalidInput));
}
#[test]
fn editing_and_grouping() {
    assert_eq!(
        run(&[
            Action::Digit(1),
            Action::Digit(2),
            Action::Digit(3),
            Action::Backspace,
        ]),
        "12"
    );
    assert_eq!(
        run(&[
            Action::Digit(5),
            Action::Decimal,
            Action::Digit(2),
            Action::ClearEntry,
        ]),
        "0"
    );
    let mut grouped = Calculator::new();
    for action in [
        Action::Digit(1),
        Action::Digit(0),
        Action::Digit(0),
        Action::Digit(0),
        Action::Add,
        Action::Digit(2),
        Action::Digit(3),
        Action::Digit(4),
        Action::Equals,
    ] {
        grouped.handle(action);
    }
    assert_eq!(grouped.display(), "1,234");
}
#[test]
fn expression_tracks_pending_and_completed_operation() {
    let mut calc = plain();
    calc.handle(Action::Digit(1));
    calc.handle(Action::Digit(2));
    calc.handle(Action::Add);
    assert_eq!(calc.expression(), "12 + ");
    calc.handle(Action::Digit(3));
    assert_eq!(calc.expression(), "12 + ");
    calc.handle(Action::Equals);
    assert_eq!(calc.expression(), "12 + 3 =");
}
#[test]
fn grouped_typing_preserves_editing_semantics() {
    let mut calc = Calculator::new();
    for action in [
        Action::Digit(1),
        Action::Digit(2),
        Action::Digit(3),
        Action::Digit(4),
    ] {
        calc.handle(action);
    }
    assert_eq!(calc.display(), "1,234");
    calc.handle(Action::Decimal);
    assert_eq!(calc.display(), "1,234.");
    calc.handle(Action::Digit(5));
    calc.handle(Action::Digit(6));
    calc.handle(Action::Digit(7));
    assert_eq!(calc.display(), "1,234.567");
    calc.handle(Action::Backspace);
    assert_eq!(calc.display(), "1,234.56");
    calc.handle(Action::Backspace);
    assert_eq!(calc.display(), "1,234.5");
    calc.handle(Action::Backspace);
    assert_eq!(calc.display(), "1,234.");
    calc.handle(Action::ToggleSign);
    assert_eq!(calc.display(), "-1,234.");
    calc.handle(Action::ToggleSign);
    assert_eq!(calc.display(), "1,234.");
    calc.handle(Action::Backspace);
    assert_eq!(calc.display(), "1,234");
    calc.handle(Action::Backspace);
    assert_eq!(calc.display(), "123");
    calc.handle(Action::Backspace);
    assert_eq!(calc.display(), "12");
    let mut large = Calculator::new();
    for action in [
        Action::Digit(1),
        Action::Digit(2),
        Action::Digit(3),
        Action::Digit(4),
        Action::Digit(5),
        Action::Digit(6),
        Action::Digit(7),
    ] {
        large.handle(action);
    }
    assert_eq!(large.display(), "1,234,567");
    large.handle(Action::Decimal);
    large.handle(Action::Digit(8));
    assert_eq!(large.display(), "1,234,567.8");
    large.handle(Action::ToggleSign);
    assert_eq!(large.display(), "-1,234,567.8");
}
#[test]
fn digit_entry_limits_leading_zeros_and_decimal_editing() {
    assert_cases(&[
        ("000000000000000001", "1"),
        ("12345678901234567", "1234567890123456"),
    ]);
    assert_cases(&[
        ("0.12345678901234567", "0.1234567890123456"),
        ("0.00", "0.00"),
    ]);
    assert_cases(&[("..5", "0.5"), ("5..", "5."), ("5.<", "5"), ("0.<", "0")]);
    assert_cases(&[("0.05<<", "0."), ("0.05<<<", "0")]);
    assert_cases(&[("5~<", "0"), ("0.5~<<", "0")]);
    assert_cases(&[("0.0000000000000001", "0.0000000000000001")]);
    let mut calc = plain();
    press(&mut calc, "12+3.5<");
    assert_eq!(calc.display(), "3.");
    assert_eq!(calc.expression(), "12 + ");
}
#[test]
fn backspace_and_clear_entry_semantics_with_pending_operations() {
    assert_cases(&[("7=<", "7"), ("9q<", "3")]);
    assert_cases(&[("7=<<", "7"), ("7=<5", "5")]);
    let mut calc = plain();
    press(&mut calc, "5*E+2=");
    assert_eq!(calc.display(), "7");
    assert_eq!(calc.expression(), "5 + 2 =");
    press(&mut calc, "C5*<+2=");
    assert_eq!(calc.display(), "7");
    assert_eq!(calc.expression(), "5 + 2 =");
    press(&mut calc, "C5+E=");
    assert_eq!(calc.display(), "5");
    assert_eq!(calc.expression(), "5 + 0 =");
    press(&mut calc, "C12+3E4=");
    assert_eq!(calc.display(), "16");
    assert_eq!(calc.expression(), "12 + 4 =");
    press(&mut calc, "C12+3E");
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.expression(), "12 + ");
}
#[test]
fn operator_replacement_chaining_and_repeated_equals() {
    assert_cases(&[
        ("5+*2=", "10"),
        ("5+*2==", "20"),
        ("2-5+3=", "0"),
        ("2+3*4==", "80"),
        ("8/2==", "2"),
    ]);
    assert_cases(&[("5-=", "0"), ("5*=", "25"), ("5/=", "1"), ("2+3=4+5=", "9")]);
    let mut calc = plain();
    press(&mut calc, "2+3*4=");
    assert_eq!(calc.display(), "20");
    assert_eq!(calc.expression(), "5 × 4 =");
    press(&mut calc, "=");
    assert_eq!(calc.display(), "80");
    assert_eq!(calc.expression(), "20 × 4 =");
    press(&mut calc, "C5+*");
    assert_eq!(calc.expression(), "5 × ");
    press(&mut calc, "2=");
    assert_eq!(calc.expression(), "5 × 2 =");
}
#[test]
fn percent_semantics_and_edges() {
    assert_cases(&[("100+10%", "10"), ("100+10%=", "110"), ("100-10%=", "90")]);
    assert_cases(&[("200*10%=", "20"), ("200/10%=", "2000"), ("50%", "0.5")]);
    assert_cases(&[("50~%", "-0.5"), ("2+3=%", "0.05"), ("100+10~%=", "90")]);
    assert_cases(&[("50+0%=", "50"), ("10/0%=", "Cannot divide by zero")]);
    assert_cases(&[("0/0%=", "Result is undefined")]);
    let mut percent = plain();
    press(&mut percent, "2+3=%");
    assert_eq!(percent.display(), "0.05");
    assert_eq!(percent.expression(), "");
    let mut calc = plain();
    press(&mut calc, "50+10%");
    assert_eq!(calc.expression(), "50 + ");
    press(&mut calc, "=");
    assert_eq!(calc.display(), "55");
    assert_eq!(calc.expression(), "50 + 5 =");
}
#[test]
fn unary_operations_on_results_and_pending_operands() {
    assert_cases(&[("9q+1=", "4"), ("2+9q*4=", "20"), ("2+2=q", "2")]);
    assert_cases(&[("4r", "0.25"), ("4~r", "-0.25"), ("2xr", "0.25")]);
    assert_cases(&[("0q", "0"), ("0~q", "0"), ("9~x", "81")]);
    assert_cases(&[("0r", "Cannot divide by zero"), ("9~q", "Invalid input")]);
    assert_cases(&[("9~q<", "Invalid input")]);
    let mut unary = plain();
    press(&mut unary, "2+3=q");
    assert_eq!(unary.display(), "2.23606797749979");
    assert_eq!(unary.expression(), "");
}
#[test]
fn negative_zero_is_normalized_across_operations() {
    assert_cases(&[("0~", "0"), ("0~5", "5"), ("0-0=", "0"), ("5~+5=", "0")]);
    assert_cases(&[("5-5=", "0"), ("5~*0=", "0"), ("0*5~=", "0")]);
    assert_cases(&[("0/5~=", "0")]);
    let mut calc = plain();
    calc.paste("-0");
    assert_eq!(calc.display(), "0");
}
#[test]
fn toggle_sign_across_entry_result_and_pending_states() {
    assert_cases(&[("5~", "-5"), ("5~~", "5"), ("0~", "0"), ("0.5~", "-0.5")]);
    assert_cases(&[("5.~", "-5."), ("2+3=~", "-5"), ("2+3=~=", "-2")]);
    assert_cases(&[("5+3~=", "2"), ("5+3~~=", "8"), ("2+9q~=", "-1")]);
    let mut calc = plain();
    press(&mut calc, "5+~");
    assert_eq!(calc.display(), "-5");
    assert_eq!(calc.expression(), "-5 + ");
    press(&mut calc, "2=");
    assert_eq!(calc.display(), "-3");
    assert_eq!(calc.expression(), "-5 + 2 =");
}
#[test]
fn grouping_rounding_and_scientific_boundaries() {
    let mut calc = Calculator::new();
    press(&mut calc, "1000000000000000*10=");
    assert_eq!(calc.display(), "1e+16");
    assert_eq!(calc.expression(), "1,000,000,000,000,000 × 10 =");
    assert_eq!(calc.history()[0].result, "1e+16");
    press(&mut calc, "C9999999999999999+0.5=");
    assert_eq!(calc.display(), "1e+16");
    press(&mut calc, "C9999999999999999+0.4=");
    assert_eq!(calc.display(), "9,999,999,999,999,999");
    press(&mut calc, "C1/3=");
    assert_eq!(calc.display(), "0.3333333333333333");
    press(&mut calc, "C1234.5~");
    assert_eq!(calc.display(), "-1,234.5");
    press(&mut calc, "C1234.5~<");
    assert_eq!(calc.display(), "-1,234.");
    press(&mut calc, "<");
    assert_eq!(calc.display(), "-1,234");
}
#[test]
fn divide_by_zero_overflow_and_recovery() {
    let mut calc = plain();
    press(&mut calc, "5/0=");
    assert_eq!(calc.display(), "Cannot divide by zero");
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    press(&mut calc, "+");
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    press(&mut calc, "7");
    assert_eq!(calc.display(), "Cannot divide by zero");
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    press(&mut calc, ".");
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    press(&mut calc, "E7");
    assert_eq!(calc.display(), "7");
    assert_eq!(calc.error(), None);
    press(&mut calc, "C5/0+");
    assert_eq!(calc.display(), "Cannot divide by zero");
    press(&mut calc, "E");
    assert_eq!(calc.display(), "0");
    press(&mut calc, "C5/0=.");
    assert_eq!(calc.display(), "Cannot divide by zero");
    press(&mut calc, "E.");
    assert_eq!(calc.display(), "0.");
    press(&mut calc, "C0/0=");
    assert_eq!(calc.display(), "Result is undefined");
    assert_eq!(calc.error(), Some(CalcError::UndefinedResult));
    press(&mut calc, "C5/0=");
    assert_eq!(calc.display(), "Cannot divide by zero");
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    press(&mut calc, "C9999999999999999x");
    assert_eq!(calc.display(), "Overflow");
    assert_eq!(calc.error(), Some(CalcError::Overflow));
    press(&mut calc, "C");
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.error(), None);
    assert_cases(&[("9999999999999999*9999999999999999=", "Overflow")]);
}
#[test]
fn memory_and_history_flows_in_standard_mode() {
    let mut calc = Calculator::new();
    press(&mut calc, "12+3=sER+5=");
    assert_eq!(calc.display(), "20");
    assert_eq!(calc.expression(), "15 + 5 =");
    assert_eq!(calc.history().len(), 2);
    assert_eq!(calc.history()[0].result, "20");
    assert_eq!(calc.history_entry_text(1).as_deref(), Some("12 + 3 = 15"));
    assert_eq!(calc.history_entry_result(1).as_deref(), Some("15"));
    calc.recall_history(1);
    assert_eq!(calc.display(), "15");
    assert_eq!(calc.expression(), "12 + 3 =");
    press(&mut calc, "+10=");
    assert_eq!(calc.display(), "25");
    press(&mut calc, "C");
    assert_eq!(calc.display(), "0");
    assert!(calc.has_memory());
    assert_eq!(calc.history().len(), 3);
    assert_eq!(calc.history_entry_text(0).as_deref(), Some("15 + 10 = 25"));
    calc.delete_history_entry(0);
    assert_eq!(calc.history().len(), 2);
    calc.handle(Action::ClearHistory);
    assert!(calc.history().is_empty());
}
#[test]
fn multi_slot_memory_keeps_newest_first_and_updates_active_slot() {
    let mut calc = plain();
    press(&mut calc, "12sC7sC3a");
    assert_eq!(calc.memory_slots(), &[Decimal::from(10), Decimal::from(12)]);
    press(&mut calc, "C2bR");
    assert_eq!(calc.display(), "8");
    assert_eq!(calc.memory_slots(), &[Decimal::from(8), Decimal::from(12)]);
    press(&mut calc, "9s");
    assert_eq!(
        calc.memory_slots(),
        &[Decimal::from(9), Decimal::from(8), Decimal::from(12)]
    );
    press(&mut calc, "c");
    assert!(!calc.has_memory());
}
