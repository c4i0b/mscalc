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

fn run(calc: Scientific, actions: &[Action]) -> Scientific {
    let mut calc = calc;
    actions.iter().for_each(|&action| calc.handle(action));
    calc
}

#[test]
fn display_precision_stays_at_sixteen_for_the_360px_layout() {
    assert_eq!(DISPLAY_SIGNIFICANT_DIGITS, 16);
    assert_eq!(
        FormatOptions::default().max_significant_digits,
        DISPLAY_SIGNIFICANT_DIGITS
    );
    let calc = run(plain(), &[Digit(1), Divide, Digit(3), Equals]);
    assert_eq!(calc.display(), "0.3333333333333333");
}

#[test]
fn dms_entry_uses_dot_separators_for_degrees_minutes_seconds() {
    let mut calc = plain();
    calc.handle_extra(Dms);
    calc = run(calc, &number("45.30.15"));
    assert!(calc.dms_entry_active());
    assert_eq!(calc.display(), "45°30'15\"");
    assert_eq!(calc.copy_text(), "45°30'15\"");
    calc.handle(Backspace);
    assert_eq!(calc.display(), "45°30'1\"");
    calc.handle(Clear);
    calc.handle_extra(Dms);
    calc = run(calc, &number("45.30"));
    assert_eq!(calc.display(), "45°30'0\"");
}

#[test]
fn dms_entry_keeps_decimal_degree_semantics_for_arithmetic_and_trig() {
    let mut calc = plain();
    calc.handle_extra(Dms);
    calc = run(calc, &number("45.30"));
    let mut expected = run(plain(), &number("45.5"));
    expected.handle(Sin);
    calc.handle(Sin);
    assert_eq!(calc.expression(), "sin(45.5)");
    calc.handle_extra(Dms);
    assert_eq!(calc.display(), expected.display());

    let mut sum = plain();
    sum.handle_extra(Dms);
    sum = run(sum, &number("45.30"));
    sum.handle(Add);
    assert_eq!(sum.expression(), "45.5 +");
    sum = run(sum, &number("15"));
    sum.handle(Equals);
    sum.handle_extra(Dms);
    assert_eq!(sum.display(), "60.5");
}

#[test]
fn dms_decimal_entry_toggle_still_converts_existing_value() {
    let mut calc = run(plain(), &number("45.5"));
    calc.handle_extra(Dms);
    assert!(!calc.dms_entry_active());
    assert_eq!(calc.display(), "45°30'0\"");
    calc.handle_extra(Dms);
    assert!(!calc.dms_active());
    assert_eq!(calc.display(), "45.5");
}

#[test]
fn leaving_dms_entry_converts_back_to_decimal_degrees() {
    let mut calc = plain();
    calc.handle_extra(Dms);
    calc = run(calc, &number("45.30"));
    calc.handle_extra(Dms);
    assert!(!calc.dms_active());
    assert_eq!(calc.display(), "45.5");
}

#[test]
fn negative_and_invalid_dms_entries_validate() {
    let mut negative = plain();
    negative.handle_extra(Dms);
    negative = run(negative, &number("45.30"));
    negative.handle(ToggleSign);
    assert_eq!(negative.display(), "-45°30'0\"");
    negative.handle(Add);
    assert_eq!(negative.expression(), "-45.5 +");

    let mut invalid = plain();
    invalid.handle_extra(Dms);
    invalid = run(invalid, &number("45.60"));
    invalid.handle(Equals);
    assert_eq!(invalid.error(), Some(CalcError::InvalidInput));
    assert_eq!(invalid.display(), "Invalid input");
    invalid = run(invalid, &[Digit(7)]);
    assert_eq!(invalid.display(), "7");
}

#[test]
fn dms_keyboard_toggle_starts_a_dms_entry() {
    let mut calc = plain();
    calc.handle_key(scientific_key_for_char('m').unwrap());
    calc = run(calc, &number("30"));
    assert_eq!(calc.display(), "30°0'0\"");
    let mut expected = run(plain(), &number("30"));
    expected.handle(Tan);
    calc.handle(Tan);
    assert_eq!(calc.expression(), "tan(30)");
    calc.handle_extra(Dms);
    assert_eq!(calc.display(), expected.display());
}
