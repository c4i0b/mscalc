use mscalc::calc::Action::*;
use mscalc::calc::format::FormatOptions;
use mscalc::calc::scientific::ScientificAction;
use mscalc::calc::{Action, CalcError, Scientific};
use rust_decimal::Decimal;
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
        let mut actions: Vec<Action> = Vec::new();
        script!(@parse actions, $($items)+);
        actions
    }};
}
fn number(text: &str) -> Vec<Action> {
    text.chars()
        .map(|ch| {
            if ch == '.' {
                Decimal
            } else {
                Digit(ch as u8 - b'0')
            }
        })
        .collect()
}
fn ungrouped() -> FormatOptions {
    FormatOptions {
        grouping: false,
        ..FormatOptions::default()
    }
}
fn plain() -> Scientific {
    Scientific::with_format(ungrouped())
}
fn run_formatted(format: FormatOptions, actions: &[Action]) -> Scientific {
    let mut calc = Scientific::with_format(format);
    actions.iter().for_each(|&action| calc.handle(action));
    calc
}
fn run(actions: &[Action]) -> Scientific {
    run_formatted(ungrouped(), actions)
}
fn then(mut calc: Scientific, actions: &[Action]) -> Scientific {
    actions.iter().for_each(|&action| calc.handle(action));
    calc
}
#[test]
fn starts_at_zero() {
    let calc = plain();
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.expression(), "");
    assert_eq!(calc.error(), None);
}
#[test]
fn basic_arithmetic_and_chained_equals() {
    let calc = run(&script!["2", Add, "3", Equals]);
    assert_eq!(calc.display(), "5");
    assert_eq!(calc.expression(), "2 + 3 =");
    assert_eq!(run(&script!["2.5", Multiply, "4", Equals]).display(), "10");
    assert_eq!(run(&script!["0.1", Add, "0.2", Equals]).display(), "0.3");
    let calc = run(&script!["12", Add, "3", Subtract, "5", Equals]);
    assert_eq!(calc.display(), "10");
    assert_eq!(calc.expression(), "12 + 3 - 5 =");
    let calc = then(calc, &script!["7"]);
    assert_eq!(calc.display(), "7");
    assert_eq!(calc.expression(), "");
}
#[test]
fn precedence_and_parentheses() {
    let calc = run(&script!["2", Add, "3", Multiply, "4"]);
    assert_eq!(calc.expression(), "2 + 3 × 4");
    let calc = then(calc, &[Equals]);
    assert_eq!(calc.display(), "14");
    assert_eq!(calc.expression(), "2 + 3 × 4 =");
    assert_eq!(
        run(&script!["8", Divide, "2", Add, "3", Equals]).display(),
        "7"
    );
    let calc = run(&script![
        OpenParen, "2", Add, "3", CloseParen, Multiply, "4", Equals
    ]);
    assert_eq!(calc.display(), "20");
    assert_eq!(calc.expression(), "(2 + 3) × 4 =");
    let calc = run(&script![
        "2", Multiply, OpenParen, "3", Add, "4", CloseParen, Equals
    ]);
    assert_eq!(calc.display(), "14");
    assert_eq!(calc.expression(), "2 × (3 + 4) =");
    let calc = run(&script![
        OpenParen, OpenParen, "2", Add, "3", CloseParen, CloseParen, Multiply, "4", Equals
    ]);
    assert_eq!(calc.display(), "20");
    assert_eq!(calc.expression(), "((2 + 3)) × 4 =");
    let calc = run(&script!["2", Add, "3", CloseParen, Equals]);
    assert_eq!(calc.display(), "5");
    assert_eq!(calc.expression(), "2 + 3 =");
    let calc = run(&script![OpenParen, "2", Add, "3", Equals]);
    assert_eq!(calc.display(), "5");
    assert_eq!(calc.error(), None);
}
#[test]
fn power_precedence_and_right_associativity() {
    let calc = run(&script!["2", Power, "3", Equals]);
    assert_eq!(calc.display(), "8");
    assert_eq!(calc.expression(), "2 ^ 3 =");
    assert_eq!(
        run(&script!["2", Add, "3", Power, "2", Equals]).display(),
        "11"
    );
    assert_eq!(
        run(&script!["2", Power, "3", Power, "2", Equals]).display(),
        "512"
    );
    assert_eq!(
        run(&script![
            OpenParen, "2", Power, "3", CloseParen, Power, "2", Equals
        ])
        .display(),
        "64"
    );
    assert_eq!(
        run(&script![
            OpenParen, "2", Add, "3", CloseParen, Power, "2", Equals
        ])
        .display(),
        "25"
    );
    assert_eq!(
        run(&script!["2", Power, "1", ToggleSign, Equals]).display(),
        "0.5"
    );
    let calc = run(&script!["0", Power, "1", ToggleSign, Equals]);
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    let calc = run(&script!["1", ToggleSign, Power, "0.5", Equals]);
    assert_eq!(calc.error(), Some(CalcError::InvalidInput));
    let calc = run(&script!["10", Power, "30", Equals]);
    assert_eq!(calc.display(), "Overflow");
    assert_eq!(calc.error(), Some(CalcError::Overflow));
    assert_eq!(then(calc, &script!["7"]).display(), "7");
}
#[test]
fn unary_groups_and_chaining() {
    let calc = run(&script![OpenParen, "2", Add, "3", CloseParen, Square]);
    assert_eq!(calc.display(), "25");
    assert_eq!(calc.expression(), "sqr(2 + 3)");
    let calc = then(calc, &script![Add, "1", Equals]);
    assert_eq!(calc.display(), "26");
    assert_eq!(calc.expression(), "sqr(2 + 3) + 1 =");
    let calc = run(&script![
        "2", Add, OpenParen, "3", Add, "4", CloseParen, Square
    ]);
    assert_eq!(calc.display(), "51");
    assert_eq!(calc.expression(), "2 + sqr(3 + 4)");
    let calc = then(calc, &[Equals]);
    assert_eq!(calc.display(), "51");
    assert_eq!(calc.expression(), "2 + sqr(3 + 4) =");
    let calc = run(&script![OpenParen, "4", Add, "5", CloseParen, SquareRoot]);
    assert_eq!(calc.display(), "3");
    assert_eq!(calc.expression(), "√(4 + 5)");
    let calc = run(&script![
        OpenParen, "0", Subtract, "9", CloseParen, SquareRoot
    ]);
    assert_eq!(calc.display(), "Invalid input");
    assert_eq!(calc.error(), Some(CalcError::InvalidInput));
    assert_eq!(
        run(&script![
            OpenParen, OpenParen, "2", Add, "3", CloseParen, CloseParen, Square
        ])
        .display(),
        "25"
    );
    let calc = run(&script!["16", SquareRoot, SquareRoot]);
    assert_eq!(calc.expression(), "√(√(16))");
    assert_eq!(calc.display(), "2");
    assert_eq!(run(&script!["9", SquareRoot]).display(), "3");
    assert_eq!(run(&script!["5", Square]).display(), "25");
    assert_eq!(run(&script!["4", Reciprocal]).display(), "0.25");
    let calc = run(&script!["5", Factorial, Square]);
    assert_eq!(calc.display(), "14400");
    assert_eq!(calc.expression(), "sqr((5)!)");
    let calc = run(&script!["9", SquareRoot]);
    assert_eq!(calc.expression(), "√(9)");
    let calc = then(calc, &script![Square, Equals]);
    assert_eq!(calc.display(), "9");
    assert_eq!(calc.expression(), "sqr(√(9)) =");
    let calc = run(&script!["2", Add, "9", SquareRoot, Equals]);
    assert_eq!(calc.display(), "5");
    assert_eq!(calc.expression(), "2 + √(9) =");
    let calc = run(&script!["2", Add, "3", Equals, Square]);
    assert_eq!(calc.display(), "25");
    assert_eq!(calc.expression(), "sqr(2 + 3) =");
    assert_eq!(then(calc, &script![Subtract, "1", Equals]).display(), "24");
}
// Legacy Percent action remains mathematical x/100; the Scientific keymap
// maps '%' to Modulo, matching Windows Calculator.
#[test]
fn percent_is_mathematical_hundredths() {
    assert_eq!(run(&script!["50", Percent]).display(), "0.5");
    let calc = run(&script!["50", Add, "10", Percent, Equals]);
    assert_eq!(calc.display(), "50.1");
    assert_eq!(calc.expression(), "50 + 10% =");
    assert_eq!(
        run(&script!["50", Subtract, "10", Percent, Equals]).display(),
        "49.9"
    );
    assert_eq!(
        run(&script!["50", Multiply, "10", Percent, Equals]).display(),
        "5"
    );
    assert_eq!(
        run(&script!["50", Divide, "10", Percent, Equals]).display(),
        "500"
    );
}
#[test]
fn editing_clear_and_entry_clear() {
    let calc = run(&script!["123", Backspace]);
    assert_eq!(calc.display(), "12");
    assert_eq!(
        then(calc, &script![Backspace, Backspace, Backspace]).display(),
        "0"
    );
    assert_eq!(run(&script!["1.25", Backspace]).display(), "1.2");
    assert_eq!(run(&script![Decimal, Backspace]).display(), "0");
    assert_eq!(run(&script!["1", Decimal, Decimal, "5"]).display(), "1.5");
    let calc = run(&script!["5", ToggleSign]);
    assert_eq!(calc.display(), "-5");
    assert_eq!(then(calc, &[ToggleSign]).display(), "5");
    assert_eq!(run(&script!["0", ToggleSign]).display(), "0");
    assert_eq!(run(&[Decimal]).display(), "0.");
    let calc = run(&script!["12", Add, "3", ClearEntry]);
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.expression(), "12 +");
    assert_eq!(then(calc, &script!["4", Equals]).display(), "16");
    let calc = run(&script!["12", Add, "3", Clear]);
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.expression(), "");
    assert_eq!(then(calc, &script!["4", Equals]).display(), "4");
    let calc = run(&script!["12", Add]);
    assert_eq!(then(calc, &script![Backspace, "4", Equals]).display(), "16");
    let calc = run(&script!["2", Add, "3", Equals, ToggleSign]);
    assert_eq!(calc.display(), "-5");
    let calc = then(calc, &script![Add, "1", Equals]);
    assert_eq!(calc.display(), "-4");
    assert_eq!(calc.expression(), "-5 + 1 =");
    let calc = then(calc, &[Clear]);
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.expression(), "");
}
#[test]
fn division_and_unary_errors_recover() {
    let calc = run(&script!["1", Divide, "0", Equals]);
    assert_eq!(calc.display(), "Cannot divide by zero");
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    let calc = then(calc, &script!["7"]);
    assert_eq!(calc.display(), "7");
    assert_eq!(calc.expression(), "");
    assert_eq!(calc.error(), None);
    let calc = run(&script!["1", Divide, "0", Equals, Decimal]);
    assert_eq!(calc.display(), "0.");
    assert_eq!(calc.error(), None);
    let calc = run(&script!["1", Divide, "0", Equals, ClearEntry]);
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.error(), None);
    let mut calc = run(&script!["1", Divide, "0", Equals]);
    for action in [SquareRoot, Add, ToggleSign, Backspace] {
        calc.handle(action);
        assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    }
    calc.handle(Clear);
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.error(), None);
    let calc = run(&script!["9", ToggleSign, SquareRoot]);
    assert_eq!(calc.display(), "Invalid input");
    assert_eq!(calc.error(), Some(CalcError::InvalidInput));
    let calc = run(&[Digit(0), Reciprocal]);
    assert_eq!(calc.display(), "Cannot divide by zero");
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
}
#[test]
fn arithmetic_precision_and_overflow() {
    let calc = run(&script!["1", Divide, "3", Equals]);
    assert_eq!(calc.display(), "0.3333333333333333");
    assert_eq!(
        run(&script!["2", Divide, "3", Equals]).display(),
        "0.6666666666666667"
    );
    assert_eq!(
        run(&script!["1", Divide, "3", Multiply, "3", Equals]).display(),
        "1"
    );
    let calc = run(&script![
        "9999999999999999",
        Multiply,
        "9999999999999999",
        Equals
    ]);
    assert_eq!(calc.display(), "Overflow");
    assert_eq!(calc.error(), Some(CalcError::Overflow));
}
#[test]
fn trigonometry_defaults_to_degrees() {
    let calc = run(&script!["0", Sin]);
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.expression(), "sin(0)");
    let calc = then(calc, &[Equals]);
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.expression(), "sin(0) =");
    assert_eq!(run(&script!["90", Sin]).display(), "1");
    assert_eq!(run(&script!["180", Cos]).display(), "-1");
    assert_eq!(run(&script!["90", Cos]).display(), "0");
    assert_eq!(run(&script!["0", Tan]).display(), "0");
    assert_eq!(run(&script!["45", Tan]).display(), "1");
}
#[test]
fn exp_and_modulo_operators() {
    let calc = run(&script!["0", Exp]);
    assert_eq!(calc.display(), "1");
    assert_eq!(calc.expression(), "exp(0)");
    assert_eq!(run(&script!["1", Exp]).display(), "2.718281828459045");
    let calc = run(&script!["17", Modulo, "5", Equals]);
    assert_eq!(calc.display(), "2");
    assert_eq!(calc.expression(), "17 mod 5 =");
    assert_eq!(
        run(&script!["2", Add, "7", Modulo, "4", Equals]).display(),
        "5"
    );
    let calc = run(&script!["17", Modulo, "0", Equals]);
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
}
#[test]
fn logarithms_and_constants() {
    let calc = run(&script!["100", Log]);
    assert_eq!(calc.display(), "2");
    assert_eq!(calc.expression(), "log(100)");
    assert_eq!(run(&script!["1000", Log]).display(), "3");
    assert_eq!(run(&script!["1", Ln]).display(), "0");
    assert_eq!(run(&script!["1", Log]).display(), "0");
    let calc = run(&script!["0", Log]);
    assert_eq!(calc.display(), "Invalid input");
    assert_eq!(calc.error(), Some(CalcError::InvalidInput));
    assert_eq!(
        run(&script!["0", Ln]).error(),
        Some(CalcError::InvalidInput)
    );
    assert_eq!(
        run(&script!["1", ToggleSign, Ln]).error(),
        Some(CalcError::InvalidInput)
    );
    assert_eq!(run(&[Pi]).display(), "3.141592653589793");
    assert_eq!(run(&[Euler]).display(), "2.718281828459045");
    assert_eq!(run(&script![Euler, Ln]).display(), "1");
    assert_eq!(run(&script![Pi, Subtract, Pi, Equals]).display(), "0");
    assert_eq!(
        run(&script!["2", Multiply, Pi, Equals]).display(),
        "6.283185307179586"
    );
}
#[test]
fn factorial_and_its_domain() {
    let calc = run(&script!["5", Factorial]);
    assert_eq!(calc.display(), "120");
    assert_eq!(calc.expression(), "(5)!");
    assert_eq!(run(&script!["0", Factorial]).display(), "1");
    assert_eq!(run(&script!["1", Factorial]).display(), "1");
    assert_eq!(run(&script!["10", Factorial]).display(), "3628800");
    assert_eq!(run(&script!["12", Factorial]).display(), "479001600");
    let calc = run(&script!["3.5", Factorial]);
    assert_eq!(calc.display(), "Invalid input");
    assert_eq!(calc.error(), Some(CalcError::InvalidInput));
    let calc = run(&script!["5", ToggleSign, Factorial]);
    assert_eq!(calc.display(), "Invalid input");
    assert_eq!(calc.error(), Some(CalcError::InvalidInput));
    let calc = run(&script!["28", Factorial]);
    assert_eq!(calc.display(), "Overflow");
    assert_eq!(calc.error(), Some(CalcError::Overflow));
    assert_eq!(
        run(&script!["171", Factorial]).error(),
        Some(CalcError::Overflow)
    );
    assert_eq!(
        run(&script!["9999999999999999", Factorial]).error(),
        Some(CalcError::Overflow)
    );
}
#[test]
fn formatting_options_and_expression_text() {
    let grouped = FormatOptions {
        grouping: true,
        ..FormatOptions::default()
    };
    let calc = run_formatted(grouped, &script!["2", Multiply, "6000", Equals]);
    assert_eq!(calc.display(), "12,000");
    assert_eq!(calc.expression(), "2 × 6,000 =");
    let calc = run(&script!["5", Add]);
    assert_eq!(calc.display(), "5");
    assert_eq!(calc.expression(), "5 +");
    let calc = then(calc, &[Equals]);
    assert_eq!(calc.display(), "5");
    assert_eq!(calc.expression(), "5 =");
    let calc = run(&script!["10", Power, "17", Equals]);
    assert_eq!(calc.display(), "1e+17");
    assert_eq!(calc.expression(), "10 ^ 17 =");
    let custom = FormatOptions {
        grouping: true,
        max_significant_digits: 16,
        decimal_separator: ',',
        group_separator: '.',
    };
    let calc = run_formatted(custom, &script!["1234.5", Add, "0", Equals]);
    assert_eq!(calc.display(), "1.234,5");
    assert_eq!(calc.expression(), "1.234,5 + 0 =");
}
#[test]
fn digit_after_equals_starts_new_expression() {
    let calc = run(&script!["2", Add, "3", Equals, "7"]);
    assert_eq!(calc.display(), "7");
    assert_eq!(calc.expression(), "");
    let calc = then(calc, &[Equals]);
    assert_eq!(calc.display(), "7");
    assert_eq!(calc.expression(), "7 =");
    let calc = then(run(&script!["2", Add, "3", Equals]), &[Equals]);
    assert_eq!(calc.display(), "5");
    assert_eq!(calc.expression(), "2 + 3 =");
}
#[test]
fn official_actions_abs_ten_pow_and_clear_entry() {
    assert_eq!(run(&script!["5", ToggleSign, Abs]).display(), "5");
    assert_eq!(run(&script!["5", ToggleSign, Abs]).expression(), "|-5|");
    assert_eq!(run(&script!["3", TenPow]).display(), "1000");
    assert_eq!(run(&script!["3", TenPow]).expression(), "10^(3)");
    assert_eq!(run(&script!["2", ToggleSign, TenPow]).display(), "0.01");
    let sum = run(&script!["3", TenPow, Add, "5", Equals]);
    assert_eq!(sum.display(), "1005");
    let calc = run(&script!["12", Add, "3", ClearEntry]);
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.expression(), "12 +");
    assert_eq!(then(calc, &script!["4", Equals]).display(), "16");
    assert_eq!(run(&script!["12", ClearEntry]).expression(), "");
}
#[test]
fn scientific_memory_and_history_flow() {
    let mut calc = plain();
    for action in script![
        "2",
        Add,
        "3",
        Equals,
        MemoryStore,
        Clear,
        "4",
        MemoryStore,
        Clear,
        "6",
        MemoryAdd
    ] {
        calc.handle(action);
    }
    assert_eq!(calc.memory_slots(), &[Decimal::from(10), Decimal::from(5)]);
    calc.handle(MemorySubtract);
    assert_eq!(calc.memory_slots(), &[Decimal::from(4), Decimal::from(5)]);
    calc.recall_memory_slot(1);
    assert_eq!(
        (calc.display().as_str(), calc.copy_text().as_str()),
        ("5", "5")
    );
    for action in script![Add, "1", Equals] {
        calc.handle(action);
    }
    assert_eq!(calc.history()[0].expression, "5 + 1 =");
    assert_eq!(calc.history()[0].result, "6");
    calc.handle(Clear);
    assert_eq!((calc.history().len(), calc.memory_slots().len()), (2, 2));
    calc.handle(ClearHistory);
    assert!(calc.history().is_empty());
}
#[test]
fn extended_actions_cover_shift_hyp_and_dms() {
    let mut calc = run(&script!["27"]);
    calc.handle_extra(ScientificAction::Cbrt);
    assert_eq!(calc.display(), "3");
    let mut calc = run(&script!["45.5"]);
    calc.handle_extra(ScientificAction::Dms);
    assert_eq!(calc.display(), "45°30'0\"");
    let mut calc = run(&script!["1"]);
    calc.handle_extra(ScientificAction::Sinh);
    assert_eq!(calc.display(), "1.175201193643801");
}
