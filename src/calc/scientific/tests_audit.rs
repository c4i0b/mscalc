use super::*;
use crate::calc::calculator::Action::*;
use crate::calc::format::FormatOptions;
use crate::calc::scientific::ScientificAction::*;

fn plain() -> Scientific {
    Scientific::with_format(FormatOptions {
        grouping: false,
        ..FormatOptions::default()
    })
}

fn number(text: &str) -> Vec<Action> {
    text.chars()
        .map(|ch| match ch {
            '.' => Decimal,
            digit => Digit(digit as u8 - b'0'),
        })
        .collect()
}

fn run(mut calc: Scientific, actions: &[Action]) -> Scientific {
    for &action in actions {
        calc.handle(action);
    }
    calc
}

#[test]
fn memory_recall_while_dms_entry_clears_dms_parsing() {
    let mut calc = run(plain(), &number("6.5"));
    calc.handle(MemoryStore);
    calc.handle(Clear);
    calc.handle_extra(Dms);
    calc = run(calc, &[Digit(2), Add]);
    calc = run(calc, &number("45.30"));
    assert!(calc.dms_entry_active());
    calc.handle(MemoryRecall);
    assert!(!calc.dms_entry_active());
    assert_eq!(calc.display(), "6°30'0\"");
    calc.handle(Equals);
    assert_eq!(calc.display(), "8°30'0\"");
}

#[test]
fn history_recall_while_dms_entry_clears_dms_parsing() {
    let calc = run(
        plain(),
        &[Digit(2), Add, Digit(4), Decimal, Digit(5), Equals],
    );
    let mut calc = calc;
    calc.handle_extra(Dms);
    calc = run(calc, &number("1"));
    calc.handle(Add);
    calc = run(calc, &number("45.30"));
    assert!(calc.dms_entry_active());
    calc.recall_history(0);
    assert!(!calc.dms_entry_active());
    assert_eq!(calc.display(), "6°30'0\"");
    calc.handle(Equals);
    assert_eq!(calc.display(), "7°30'0\"");
}

#[test]
fn angle_unit_cycles_and_setters_stay_frozen_during_error() {
    let mut calc = plain();
    assert_eq!(calc.angle_unit(), AngleUnit::Degrees);
    assert_eq!(calc.cycle_angle_unit(), AngleUnit::Radians);
    assert_eq!(calc.cycle_angle_unit(), AngleUnit::Gradians);
    assert_eq!(calc.cycle_angle_unit(), AngleUnit::Degrees);
    calc.handle_extra(Fe);
    calc.handle_extra(Dms);
    calc.handle(Add);
    calc.handle(Shift);
    calc.toggle_hyp();
    calc = run(calc, &[Digit(1), Divide, Digit(0), Equals]);
    assert!(calc.is_error());
    let before = calc.clone();
    calc.set_angle_unit(AngleUnit::Radians);
    assert_eq!(calc.cycle_angle_unit(), AngleUnit::Degrees);
    calc.toggle_hyp();
    calc.toggle_fe();
    calc.toggle_dms();
    calc.handle(Shift);
    calc.handle_extra(Fe);
    calc.handle_extra(Dms);
    calc.handle_extra(Floor);
    assert_eq!(calc, before);
    calc.handle(Digit(7));
    assert!(!calc.is_error());
    assert_eq!(calc.display(), "7");
}

#[test]
fn shifted_actions_clear_shift_state() {
    let mut calc = plain();
    calc.handle(Shift);
    assert!(calc.shift_active());
    calc.handle_extra(Cube);
    assert!(!calc.shift_active());
    calc.handle(Shift);
    calc.handle(Exp);
    assert!(!calc.shift_active());
    let mut calc = run(plain(), &[Digit(1)]);
    calc.handle(Shift);
    calc.handle_extra(Asin);
    assert!(!calc.shift_active());
    assert_eq!(calc.display(), "90");
    calc.handle(Shift);
    assert!(calc.shift_active());
    calc.handle(Shift);
    assert!(!calc.shift_active());
}

#[test]
fn clear_control_tracks_entry_input_state() {
    let mut calc = plain();
    assert!(!calc.entry_has_input());
    calc = run(calc, &[Decimal]);
    assert!(calc.entry_has_input());
    calc.handle(Clear);
    assert!(!calc.entry_has_input());
    calc = run(calc, &number("7"));
    assert!(calc.entry_has_input());
    calc.handle(Backspace);
    assert!(!calc.entry_has_input());
    calc = run(calc, &[Digit(5), Add]);
    assert!(!calc.entry_has_input());
    calc = run(calc, &[Digit(3)]);
    assert!(calc.entry_has_input());
    calc.handle(Equals);
    assert!(!calc.entry_has_input());
    calc = run(calc, &[Digit(1), Divide, Digit(0), Equals]);
    assert!(!calc.entry_has_input());
}

#[test]
fn official_dms_and_degrees_numeric_actions() {
    let calc = run(plain(), &number("2.999"));
    let mut calc = calc;
    calc.handle_extra(DmsConvert);
    assert_eq!(calc.display(), "2.59564");
    calc.handle_extra(Degrees);
    assert_eq!(calc.display(), "2.999");
    let mut invalid = run(plain(), &number("2.6"));
    invalid.handle_extra(Degrees);
    assert_eq!(invalid.error(), Some(CalcError::InvalidInput));
}

#[test]
fn floor_ceil_rand_and_reciprocal_trig_actions() {
    let mut calc = run(plain(), &number("2.3"));
    calc.handle_extra(Floor);
    assert_eq!(calc.display(), "2");
    let mut calc = run(plain(), &number("2.3"));
    calc.handle_extra(Ceil);
    assert_eq!(calc.display(), "3");
    for (operand, action, expected) in [
        ("60", Sec, "2"),
        ("30", Csc, "2"),
        ("45", Cot, "1"),
        ("2", Asec, "60"),
        ("2", Acsc, "30"),
        ("1", Acot, "45"),
        ("0", Sech, "1"),
        ("1", Csch, "0.8509181282393216"),
        ("1", Asech, "0"),
        ("1", Acsch, "0.881373587019543"),
        ("2", Acoth, "0.5493061443340548"),
    ] {
        let mut calc = run(plain(), &number(operand));
        calc.handle_extra(action);
        assert_eq!(calc.display(), expected, "{action:?}({operand})");
    }
    let mut calc = run(plain(), &[Digit(0)]);
    calc.handle_extra(Csc);
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    let mut calc = run(plain(), &[Digit(1)]);
    calc.handle_extra(Acoth);
    assert_eq!(calc.error(), Some(CalcError::InvalidInput));

    let mut calc = plain();
    calc.handle_extra(Rand);
    let first: rust_decimal::Decimal = calc.display().parse().unwrap();
    assert!(first > rust_decimal::Decimal::ZERO && first < rust_decimal::Decimal::ONE);
    calc.handle(Clear);
    calc.handle_extra(Rand);
    let second: rust_decimal::Decimal = calc.display().parse().unwrap();
    assert!(second > rust_decimal::Decimal::ZERO && second < rust_decimal::Decimal::ONE);
    assert_ne!(first, second);
}
