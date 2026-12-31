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
fn f_e_toggles_scientific_display_for_entry_and_result() {
    let mut calc = run(plain(), &number("1234"));
    calc.handle_extra(Fe);
    assert!(calc.fe_active());
    assert_eq!(calc.display(), "1.234e+3");
    assert_eq!(calc.copy_text(), "1.234e+3");
    calc.handle(Digit(5));
    assert_eq!(calc.display(), "1.2345e+4");
    calc.handle_extra(Fe);
    assert!(!calc.fe_active());
    assert_eq!(calc.display(), "12345");
    let mut zero = run(plain(), &[Digit(0)]);
    zero.handle_extra(Fe);
    assert_eq!(zero.display(), "0");
    let mut small = run(plain(), &number("0.00123"));
    small.handle_extra(Fe);
    assert_eq!(small.display(), "1.23e-3");
    let mut calc = run(plain(), &number("12"));
    calc.handle(Add);
    calc.handle(Digit(3));
    calc.handle(Equals);
    calc.handle_extra(Fe);
    assert_eq!(calc.display(), "1.5e+1");
    assert_eq!(calc.copy_text(), "1.5e+1");
    calc.handle(Clear);
    assert!(!calc.fe_active());
}

#[test]
fn f_e_and_dms_are_mutually_exclusive_display_modes() {
    let mut calc = run(plain(), &number("45.5"));
    calc.handle_extra(Dms);
    assert!(calc.dms_active());
    assert_eq!(calc.display(), "45°30'0\"");
    calc.handle_extra(Fe);
    assert!(calc.fe_active());
    assert!(!calc.dms_active());
    assert_eq!(calc.display(), "4.55e+1");
    calc.handle_extra(Dms);
    assert!(calc.dms_active());
    assert!(!calc.fe_active());
    assert_eq!(calc.display(), "45°30'0\"");
}

#[test]
fn dms_display_keeps_decimal_degree_semantics_for_trig() {
    let direct = run(plain(), &number("45.5"));
    let mut direct = direct;
    direct.handle(Sin);
    let expected = direct.display();
    let mut dms = run(plain(), &number("45.5"));
    dms.handle_extra(Dms);
    assert_eq!(dms.display(), "45°30'0\"");
    dms.handle(Sin);
    assert_eq!(dms.expression(), "sin(45.5)");
    dms.handle_extra(Dms);
    assert_eq!(dms.display(), expected);
    let mut asin = run(plain(), &number("1"));
    asin.handle_extra(Dms);
    asin.handle_extra(Asin);
    assert_eq!(asin.display(), "90°0'0\"");
}

#[test]
fn scientific_keys_dispatch_official_chords_and_extras() {
    let mut calc = run(plain(), &number("12"));
    calc.handle_key(scientific_key_for_char('v').unwrap());
    assert!(calc.fe_active());
    assert_eq!(calc.display(), "1.2e+1");
    calc.handle_key(scientific_key_for_char('m').unwrap());
    assert!(calc.dms_active());
    assert!(!calc.fe_active());
    let mut calc = run(plain(), &number("27"));
    calc.handle_key(scientific_key_for_char('b').unwrap());
    assert_eq!(calc.display(), "3");
    let mut calc = run(plain(), &number("9"));
    calc.handle_key(scientific_key_for_char('#').unwrap());
    assert_eq!(calc.display(), "729");
    let mut calc = run(plain(), &number("1000"));
    calc.handle_key(scientific_key_for_char('L').unwrap());
    calc = run(calc, &number("10"));
    calc.handle(Equals);
    assert_eq!(calc.display(), "3");
}
