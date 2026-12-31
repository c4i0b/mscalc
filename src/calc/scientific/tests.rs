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

fn script(parts: &[&str]) -> Vec<Action> {
    let mut actions = Vec::new();
    for part in parts {
        match *part {
            "sin" => actions.push(Sin),
            "cos" => actions.push(Cos),
            "tan" => actions.push(Tan),
            "log" => actions.push(Log),
            "ln" => actions.push(Ln),
            "exp" => actions.push(Exp),
            "sqrt" => actions.push(SquareRoot),
            "square" => actions.push(Square),
            "recip" => actions.push(Reciprocal),
            "factorial" => actions.push(Factorial),
            "abs" => actions.push(Abs),
            "tenpow" => actions.push(TenPow),
            "clear_entry" => actions.push(ClearEntry),
            "clear" => actions.push(Clear),
            "equals" => actions.push(Equals),
            "add" => actions.push(Add),
            "subtract" => actions.push(Subtract),
            "multiply" => actions.push(Multiply),
            "divide" => actions.push(Divide),
            "mod" => actions.push(Modulo),
            "pi" => actions.push(Pi),
            "e" => actions.push(Euler),
            "neg" => actions.push(ToggleSign),
            "percent" => actions.push(Percent),
            "(" => actions.push(OpenParen),
            ")" => actions.push(CloseParen),
            text => actions.extend(number(text)),
        }
    }
    actions
}

fn display(calc: Scientific, parts: &[&str]) -> String {
    run(calc, &script(parts)).display()
}

fn expression(calc: Scientific, parts: &[&str]) -> String {
    run(calc, &script(parts)).expression()
}

#[test]
fn angle_unit_defaults_to_degrees_and_parses_all_units() {
    let calc = plain();
    assert_eq!(calc.angle_unit(), AngleUnit::Degrees);
    assert_eq!(AngleUnit::default(), AngleUnit::Degrees);
    for (text, unit) in [
        ("radians", AngleUnit::Radians),
        ("degrees", AngleUnit::Degrees),
        ("gradians", AngleUnit::Gradians),
    ] {
        assert_eq!(AngleUnit::parse(text), Ok(unit));
        assert_eq!(unit.as_str(), text);
    }
    let error = AngleUnit::parse("grad").unwrap_err();
    assert!(error.contains("grad"));
    assert!(AngleUnit::parse("Radians").is_err());
    assert_eq!(display(plain(), &["90", "sin"]), "1");

    let mut calc = calc.with_angle_unit(AngleUnit::Degrees);
    assert_eq!(calc.angle_unit(), AngleUnit::Degrees);
    calc.set_angle_unit(AngleUnit::Radians);
    assert_eq!(calc.angle_unit(), AngleUnit::Radians);
    let radians = || plain().with_angle_unit(AngleUnit::Radians);
    assert_eq!(
        display(radians(), &["(", "pi", "divide", "2", ")", "sin"]),
        "1"
    );
    assert_eq!(
        display(radians(), &["(", "pi", "divide", "6", ")", "sin"]),
        "0.5"
    );
}

#[test]
fn degrees_use_degree_input_for_trig() {
    let degrees = || plain().with_angle_unit(AngleUnit::Degrees);
    assert_eq!(display(degrees(), &["90", "sin"]), "1");
    assert_eq!(display(degrees(), &["90", "cos"]), "0");
    assert_eq!(display(degrees(), &["45", "tan"]), "1");
    assert_eq!(display(degrees(), &["30", "sin"]), "0.5");
    assert_eq!(display(degrees(), &["60", "cos"]), "0.5");
    assert_eq!(display(degrees(), &["180", "cos"]), "-1");
    assert_eq!(display(degrees(), &["90", "neg", "sin"]), "-1");
    assert_eq!(display(degrees(), &["0", "tan"]), "0");
    assert_eq!(expression(degrees(), &["90", "sin", "equals"]), "sin(90) =");
}

#[test]
fn gradians_use_gradian_input_for_trig() {
    let gradians = || plain().with_angle_unit(AngleUnit::Gradians);
    assert_eq!(display(gradians(), &["100", "sin"]), "1");
    assert_eq!(display(gradians(), &["100", "cos"]), "0");
    assert_eq!(display(gradians(), &["200", "sin"]), "0");
    assert_eq!(display(gradians(), &["200", "cos"]), "-1");
    assert_eq!(display(gradians(), &["400", "sin"]), "0");
    assert_eq!(display(gradians(), &["400", "cos"]), "1");
}

#[test]
fn angle_unit_survives_clear_and_error_reset() {
    let mut calc = plain().with_angle_unit(AngleUnit::Degrees);
    calc.handle(Digit(9));
    calc.handle(Digit(0));
    calc.handle(Sin);
    calc.handle(Clear);
    assert_eq!(calc.angle_unit(), AngleUnit::Degrees);
    calc.handle(Digit(9));
    calc.handle(Digit(0));
    calc.handle(Sin);
    assert_eq!(calc.display(), "1");

    calc.handle(Divide);
    calc.handle(Digit(0));
    calc.handle(Equals);
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    calc.handle(Digit(9));
    calc.handle(Digit(0));
    calc.handle(Sin);
    assert_eq!(calc.angle_unit(), AngleUnit::Degrees);
    assert_eq!(calc.display(), "1");
}

#[test]
fn trig_precision_snaps_exact_boundaries() {
    let calc = plain().with_angle_unit(AngleUnit::Radians);
    assert_eq!(
        display(calc.clone(), &["(", "pi", "divide", "2", ")", "sin"]),
        "1"
    );
    assert_eq!(
        display(calc.clone(), &["(", "pi", "divide", "2", ")", "cos"]),
        "0"
    );
    assert_eq!(
        display(calc.clone(), &["(", "pi", "divide", "4", ")", "tan"]),
        "1"
    );
    assert_eq!(display(calc.clone(), &["pi", "cos"]), "-1");
    assert_eq!(display(calc.clone(), &["0", "sin"]), "0");
    assert_eq!(display(calc.clone(), &["0", "cos"]), "1");
    let degrees = plain().with_angle_unit(AngleUnit::Degrees);
    assert_eq!(display(degrees.clone(), &["30", "sin"]), "0.5");
    assert_eq!(display(degrees, &["30", "tan"]), "0.5773502691896258");
    assert_eq!(display(calc, &["e", "ln"]), "1");
}

#[test]
fn logs_roots_and_percent_precision() {
    let calc = plain();
    assert_eq!(display(calc.clone(), &["1000", "log"]), "3");
    assert_eq!(display(calc.clone(), &["0.001", "log"]), "-3");
    assert_eq!(display(calc.clone(), &["e", "ln"]), "1");
    assert_eq!(display(calc.clone(), &["0", "tan"]), "0");
    assert_eq!(
        expression(calc.clone(), &["0", "sin", "equals"]),
        "sin(0) ="
    );
    assert_eq!(display(calc.clone(), &["2", "sqrt"]), "1.414213562373095");
    assert_eq!(display(calc.clone(), &["9", "sqrt"]), "3");
    assert_eq!(display(calc.clone(), &["2.25", "sqrt"]), "1.5");
    assert_eq!(display(calc.clone(), &["50", "percent"]), "0.5");
    assert_eq!(display(calc.clone(), &["200", "percent"]), "2");
    assert_eq!(display(calc.clone(), &["0.5", "percent"]), "0.005");
    let calc = run(calc, &script(&["50", "add", "10", "percent", "equals"]));
    assert_eq!(calc.display(), "50.1");
}

#[test]
fn exp_is_unary_exponential() {
    let calc = plain();
    assert_eq!(display(calc.clone(), &["0", "exp"]), "1");
    assert_eq!(display(calc.clone(), &["1", "exp"]), "2.718281828459045");
    assert_eq!(expression(calc.clone(), &["0", "exp"]), "exp(0)");
    let calc = run(calc, &script(&["0", "exp", "equals"]));
    assert_eq!(calc.display(), "1");
    assert_eq!(calc.expression(), "exp(0) =");
    let calc = run(plain(), &script(&["100", "exp"]));
    assert_eq!(calc.error(), Some(CalcError::Overflow));
}

#[test]
fn modulo_uses_multiplicative_precedence() {
    assert_eq!(display(plain(), &["17", "mod", "5", "equals"]), "2");
    assert_eq!(
        expression(plain(), &["17", "mod", "5", "equals"]),
        "17 mod 5 ="
    );
    assert_eq!(
        display(plain(), &["2", "add", "7", "mod", "4", "equals"]),
        "5"
    );
    assert_eq!(
        display(plain(), &["10", "mod", "6", "mod", "2", "equals"]),
        "0"
    );
    assert_eq!(
        display(plain(), &["3", "multiply", "7", "mod", "4", "equals"]),
        "1"
    );
    let calc = run(plain(), &script(&["17", "mod", "0", "equals"]));
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    assert_eq!(calc.display(), "Cannot divide by zero");
}

#[test]
fn abs_is_unary_absolute_value() {
    let calc = plain();
    assert_eq!(display(calc.clone(), &["5", "abs"]), "5");
    assert_eq!(display(calc.clone(), &["5", "neg", "abs"]), "5");
    assert_eq!(display(calc.clone(), &["0", "abs"]), "0");
    assert_eq!(expression(calc.clone(), &["5", "abs"]), "|5|");
    assert_eq!(
        expression(calc.clone(), &["5", "neg", "abs", "equals"]),
        "|-5| ="
    );
    assert_eq!(
        display(calc.clone(), &["(", "2", "subtract", "7", ")", "abs"]),
        "5"
    );
    assert_eq!(
        display(calc.clone(), &["2", "add", "5", "neg", "abs", "equals"]),
        "7"
    );
}

#[test]
fn ten_pow_is_unary_power_of_ten() {
    let calc = plain();
    assert_eq!(display(calc.clone(), &["0", "tenpow"]), "1");
    assert_eq!(display(calc.clone(), &["3", "tenpow"]), "1000");
    assert_eq!(display(calc.clone(), &["2", "neg", "tenpow"]), "0.01");
    assert_eq!(expression(calc.clone(), &["3", "tenpow"]), "10^(3)");
    let calc = run(calc, &script(&["3", "tenpow", "equals"]));
    assert_eq!(calc.display(), "1000");
    assert_eq!(calc.expression(), "10^(3) =");
    assert_eq!(
        run(plain(), &script(&["3", "tenpow", "add", "5", "equals"])).display(),
        "1005"
    );
    let calc = run(plain(), &script(&["1000", "tenpow"]));
    assert_eq!(calc.error(), Some(CalcError::Overflow));
}

#[test]
fn clear_entry_combines_clear_and_ce_behaviour() {
    let calc = run(plain(), &script(&["12", "add", "3"]));
    let calc = run(calc, &[ClearEntry]);
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.expression(), "12 +");
    let fresh = run(plain(), &script(&["12", "clear_entry"]));
    assert_eq!(fresh.display(), "0");
    assert_eq!(fresh.expression(), "");
    let done = run(
        plain(),
        &script(&["2", "add", "3", "equals", "clear_entry"]),
    );
    assert_eq!(done.display(), "0");
    assert_eq!(done.expression(), "");
}

fn extra(calc: Scientific, action: ScientificAction) -> Scientific {
    let mut calc = calc;
    calc.handle_extra(action);
    calc
}

#[test]
fn shift_and_hyp_toggles_track_and_reset() {
    let mut calc = plain();
    assert!(!calc.shift_active());
    calc.handle(Shift);
    assert!(calc.shift_active());
    calc.handle(Shift);
    assert!(!calc.shift_active());
    calc.toggle_hyp();
    assert!(calc.hyp_active());
    calc.toggle_hyp();
    assert!(!calc.hyp_active());
    calc.handle(Shift);
    calc.toggle_hyp();
    calc.handle(Clear);
    assert!(!calc.shift_active());
    assert!(!calc.hyp_active());
}

#[test]
fn cube_cbrt_and_two_pow_are_unary_extensions() {
    let calc = extra(run(plain(), &script(&["3"])), Cube);
    assert_eq!(calc.display(), "27");
    assert_eq!(calc.expression(), "cube(3)");
    let calc = extra(plain(), Cbrt);
    assert_eq!(calc.display(), "0");
    let calc = extra(run(plain(), &script(&["27"])), Cbrt);
    assert_eq!(calc.display(), "3");
    assert_eq!(calc.expression(), "³√(27)");
    let calc = extra(run(plain(), &script(&["8", "neg"])), Cbrt);
    assert_eq!(calc.display(), "-2");
    let calc = extra(run(plain(), &script(&["2"])), Cbrt);
    assert_eq!(calc.display(), "1.259921049894873");
    let calc = extra(run(plain(), &script(&["(", "8", "add", "19", ")"])), Cbrt);
    assert_eq!(calc.display(), "3");
    assert_eq!(calc.expression(), "³√(8 + 19)");
    let calc = extra(run(plain(), &script(&["2", "add", "3"])), Cube);
    assert_eq!(calc.display(), "29");
    assert_eq!(calc.expression(), "2 + cube(3)");
    let calc = extra(calc, Cube);
    assert_eq!(calc.display(), "19685");
    assert_eq!(calc.expression(), "2 + cube(cube(3))");
    let calc = extra(plain(), TwoPow);
    assert_eq!(calc.display(), "1");
    let calc = extra(run(plain(), &script(&["3"])), TwoPow);
    assert_eq!(calc.display(), "8");
    assert_eq!(calc.expression(), "2^(3)");
    let calc = run(plain(), &script(&["1", "neg"]));
    assert_eq!(extra(calc, TwoPow).display(), "0.5");
    let calc = extra(run(plain(), &script(&["1000"])), TwoPow);
    assert_eq!(calc.error(), Some(CalcError::Overflow));
    let calc = extra(run(plain(), &script(&["9999999999999999"])), Cube);
    assert_eq!(calc.error(), Some(CalcError::Overflow));
}

#[test]
fn y_root_and_log_base_binary_extensions() {
    let calc = run(plain(), &script(&["81"]));
    let calc = extra(calc, YRoot);
    let calc = run(calc, &script(&["4", "equals"]));
    assert_eq!(calc.display(), "3");
    assert_eq!(calc.expression(), "81 ʸ√ 4 =");
    let calc = run(plain(), &script(&["27"]));
    let calc = extra(calc, YRoot);
    assert_eq!(run(calc, &script(&["3", "equals"])).display(), "3");
    let calc = run(plain(), &script(&["8", "neg"]));
    let calc = extra(calc, YRoot);
    assert_eq!(run(calc, &script(&["3", "equals"])).display(), "-2");
    let calc = run(plain(), &script(&["2", "add", "81"]));
    let calc = extra(calc, YRoot);
    assert_eq!(run(calc, &script(&["4", "equals"])).display(), "5");
    let calc = run(plain(), &script(&["8"]));
    let calc = extra(calc, YRoot);
    let calc = run(calc, &script(&["0", "equals"]));
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    let calc = run(plain(), &script(&["8", "neg"]));
    let calc = extra(calc, YRoot);
    let calc = run(calc, &script(&["2", "equals"]));
    assert_eq!(calc.error(), Some(CalcError::InvalidInput));
    let calc = run(plain(), &script(&["8"]));
    let calc = extra(calc, LogBase);
    let calc = run(calc, &script(&["2", "equals"]));
    assert_eq!(calc.display(), "3");
    assert_eq!(calc.expression(), "8 log_y 2 =");
    let calc = run(plain(), &script(&["16"]));
    let calc = extra(calc, LogBase);
    assert_eq!(run(calc, &script(&["2", "equals"])).display(), "4");
    let calc = run(plain(), &script(&["1", "add", "8"]));
    let calc = extra(calc, LogBase);
    assert_eq!(run(calc, &script(&["2", "equals"])).display(), "4");
    let calc = run(plain(), &script(&["8"]));
    let calc = extra(calc, LogBase);
    let calc = run(calc, &script(&["1", "equals"]));
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    let calc = run(plain(), &script(&["8"]));
    let calc = extra(calc, LogBase);
    let calc = run(calc, &script(&["0", "equals"]));
    assert_eq!(calc.error(), Some(CalcError::InvalidInput));
    let calc = run(plain(), &script(&["0"]));
    let calc = extra(calc, LogBase);
    assert_eq!(
        run(calc, &script(&["10", "equals"])).error(),
        Some(CalcError::InvalidInput)
    );
}

#[test]
fn hyperbolic_and_inverse_trig_hyperbolic_extensions() {
    for (operand, action, expected) in [
        ("0", Sinh, "0"),
        ("0", Cosh, "1"),
        ("0", Tanh, "0"),
        ("1", Sinh, "1.175201193643801"),
        ("1", Cosh, "1.543080634815244"),
        ("1", Tanh, "0.7615941559557649"),
        ("2", Sinh, "3.626860407847019"),
        ("2", Cosh, "3.762195691083631"),
        ("2", Tanh, "0.9640275800758169"),
        ("1", Asinh, "0.881373587019543"),
        ("0", Asinh, "0"),
        ("1", Acosh, "0"),
        ("2", Acosh, "1.316957896924817"),
        ("0", Atanh, "0"),
        ("0.5", Atanh, "0.5493061443340548"),
    ] {
        let calc = run(plain(), &script(&[operand]));
        let calc = extra(calc, action);
        assert_eq!(calc.display(), expected, "{action:?}({operand})");
    }
    let calc = extra(run(plain(), &script(&["1"])), Sinh);
    assert_eq!(calc.expression(), "sinh(1)");
    let calc = extra(run(plain(), &script(&["0.5"])), Asin);
    assert_eq!(calc.display(), "30");
    assert_eq!(calc.expression(), "asin(0.5)");
    for (operand, action, expected) in [
        ("1", Asin, "90"),
        ("0", Acos, "90"),
        ("1", Atan, "45"),
        ("0", Atan, "0"),
    ] {
        let calc = run(plain(), &script(&[operand]));
        let calc = extra(calc, action);
        assert_eq!(calc.display(), expected, "{action:?}({operand})");
    }
    let calc = run(plain(), &script(&["1", "neg"]));
    assert_eq!(extra(calc, Acos).display(), "180");
    let calc = run(plain(), &script(&["1", "neg"]));
    assert_eq!(extra(calc, Atan).display(), "-45");
    let radians = plain().with_angle_unit(AngleUnit::Radians);
    let calc = run(radians, &script(&["0.5"]));
    assert_eq!(extra(calc, Asin).display(), "0.5235987755982989");
    let radians = plain().with_angle_unit(AngleUnit::Radians);
    let calc = run(radians, &script(&["1"]));
    assert_eq!(extra(calc, Atan).display(), "0.7853981633974483");
    let gradians = plain().with_angle_unit(AngleUnit::Gradians);
    let calc = run(gradians, &script(&["1"]));
    assert_eq!(extra(calc, Asin).display(), "100");
    for (operand, action) in [("2", Asin), ("2", Acos), ("0.5", Acosh), ("1", Atanh)] {
        let calc = run(plain(), &script(&[operand]));
        let calc = extra(calc, action);
        assert_eq!(calc.error(), Some(CalcError::InvalidInput));
    }
    let calc = run(plain(), &script(&["1", "neg"]));
    assert_eq!(extra(calc, Atanh).error(), Some(CalcError::InvalidInput));
}

#[test]
fn dms_toggles_display_and_formats_degrees_minutes_seconds() {
    let mut calc = run(plain(), &script(&["45.5"]));
    calc.handle_extra(Dms);
    assert!(calc.dms_active());
    assert_eq!(calc.display(), "45°30'0\"");
    assert_eq!(calc.copy_text(), "45°30'0\"");
    calc.handle_extra(Dms);
    assert!(!calc.dms_active());
    assert_eq!(calc.display(), "45.5");
    let mut calc = run(plain(), &script(&["30", "add", "15.5", "equals"]));
    calc.handle_extra(Dms);
    assert_eq!(calc.display(), "45°30'0\"");
    calc.handle_extra(Dms);
    assert_eq!(calc.display(), "45.5");
    let calc = run(plain(), &script(&["1.5", "neg"]));
    let calc = extra(calc, Dms);
    assert_eq!(calc.display(), "-1°30'0\"");
    let calc = run(plain(), &script(&["0.01"]));
    let calc = extra(calc, Dms);
    assert_eq!(calc.display(), "0°0'36\"");
    let mut calc = extra(plain(), Dms);
    calc.handle(Clear);
    assert!(!calc.dms_active());
}
