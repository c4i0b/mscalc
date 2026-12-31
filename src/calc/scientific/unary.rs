use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, MathematicalOps};

use super::super::calculator::Action;
use super::super::calculator::CalcError::{self, DivideByZero, InvalidInput, Overflow};
use super::AngleUnit;
use super::actions::ScientificAction;
use super::extended::{apply_extra_unary, format_extra_unary};

// 27! is the largest factorial that fits in rust_decimal's 96-bit mantissa.
const MAX_FACTORIAL: u32 = 27;
const TRIG_EPSILON_SCALE: u32 = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum UnaryAction {
    Base(Action),
    Extra(ScientificAction),
}

pub(super) fn apply_unary_action(
    action: UnaryAction,
    operand: Decimal,
    angle_unit: AngleUnit,
) -> Result<Decimal, CalcError> {
    match action {
        UnaryAction::Base(action) => apply_unary(action, operand, angle_unit),
        UnaryAction::Extra(action) => apply_extra_unary(action, operand, angle_unit),
    }
}

fn apply_unary(
    action: Action,
    operand: Decimal,
    angle_unit: AngleUnit,
) -> Result<Decimal, CalcError> {
    match action {
        Action::SquareRoot if operand < Decimal::ZERO => Err(InvalidInput),
        Action::SquareRoot => operand.sqrt().ok_or(Overflow),
        Action::Square => operand.checked_mul(operand).ok_or(Overflow),
        Action::Reciprocal if operand.is_zero() => Err(DivideByZero),
        Action::Reciprocal => Decimal::ONE.checked_div(operand).ok_or(Overflow),
        Action::Abs => Ok(operand.abs()),
        Action::TenPow => Decimal::from(10).checked_powd(operand).ok_or(Overflow),
        // Legacy Percent action; the Scientific keymap maps '%' to Modulo.
        Action::Percent => operand.checked_div(Decimal::ONE_HUNDRED).ok_or(Overflow),
        Action::Exp => operand.checked_exp().ok_or(Overflow),
        Action::Sin | Action::Cos | Action::Tan => trig(action, operand, angle_unit),
        Action::Log if operand <= Decimal::ZERO => Err(InvalidInput),
        Action::Log => operand.checked_log10().ok_or(Overflow),
        Action::Ln if operand <= Decimal::ZERO => Err(InvalidInput),
        Action::Ln => operand.checked_ln().ok_or(Overflow),
        Action::Factorial => factorial(operand),
        _ => unreachable!(),
    }
}

pub(super) fn trig(
    action: Action,
    operand: Decimal,
    angle_unit: AngleUnit,
) -> Result<Decimal, CalcError> {
    let radians = match angle_unit {
        AngleUnit::Radians => operand,
        AngleUnit::Degrees => operand
            .checked_mul(Decimal::PI)
            .and_then(|value| value.checked_div(Decimal::from(180)))
            .ok_or(Overflow)?,
        AngleUnit::Gradians => operand
            .checked_mul(Decimal::PI)
            .and_then(|value| value.checked_div(Decimal::from(200)))
            .ok_or(Overflow)?,
    };
    match action {
        Action::Sin => radians.checked_sin().map(snap_trig).ok_or(Overflow),
        Action::Cos => radians.checked_cos().map(snap_trig).ok_or(Overflow),
        Action::Tan => {
            let sin = radians.checked_sin().map(snap_trig).ok_or(Overflow)?;
            let cos = radians.checked_cos().map(snap_trig).ok_or(Overflow)?;
            sin.checked_div(cos).map(snap_trig).ok_or(Overflow)
        }
        _ => unreachable!(),
    }
}

fn snap_trig(value: Decimal) -> Decimal {
    let epsilon = Decimal::new(1, TRIG_EPSILON_SCALE);
    if value.abs() < epsilon {
        Decimal::ZERO
    } else if (value - Decimal::ONE).abs() < epsilon {
        Decimal::ONE
    } else if (value + Decimal::ONE).abs() < epsilon {
        -Decimal::ONE
    } else {
        value
    }
}

fn factorial(operand: Decimal) -> Result<Decimal, CalcError> {
    if operand < Decimal::ZERO || !operand.fract().is_zero() {
        return Err(InvalidInput);
    }
    if operand > Decimal::from(MAX_FACTORIAL) {
        return Err(Overflow);
    }
    let limit = operand.to_u32().ok_or(Overflow)?;
    let mut result = Decimal::ONE;
    for factor in 2..=limit {
        result = result.checked_mul(Decimal::from(factor)).ok_or(Overflow)?;
    }
    Ok(result)
}

pub(super) fn format_unary_action(action: UnaryAction, argument: &str) -> String {
    match action {
        UnaryAction::Base(action) => format_unary(action, argument),
        UnaryAction::Extra(action) => format_extra_unary(action, argument),
    }
}

fn format_unary(action: Action, argument: &str) -> String {
    match action {
        Action::SquareRoot => format!("√({argument})"),
        Action::Square => format!("sqr({argument})"),
        Action::Reciprocal => format!("1/({argument})"),
        Action::Abs => format!("|{argument}|"),
        Action::TenPow => format!("10^({argument})"),
        Action::Percent => format!("{argument}%"),
        Action::Sin => format!("sin({argument})"),
        Action::Cos => format!("cos({argument})"),
        Action::Tan => format!("tan({argument})"),
        Action::Log => format!("log({argument})"),
        Action::Ln => format!("ln({argument})"),
        Action::Exp => format!("exp({argument})"),
        Action::Factorial => format!("({argument})!"),
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn factorial_domain_and_limits() {
        assert_eq!(factorial(Decimal::ZERO), Ok(Decimal::ONE));
        assert_eq!(factorial(Decimal::ONE), Ok(Decimal::ONE));
        assert_eq!(factorial(Decimal::from(5)), Ok(Decimal::from(120)));
        assert_eq!(
            factorial(Decimal::from(MAX_FACTORIAL)),
            Ok(Decimal::from_str("10888869450418352160768000000").unwrap())
        );
        assert_eq!(factorial(Decimal::from(-1)), Err(InvalidInput));
        assert_eq!(
            factorial(Decimal::from_str("3.5").unwrap()),
            Err(InvalidInput)
        );
        assert_eq!(factorial(Decimal::from(MAX_FACTORIAL + 1)), Err(Overflow));
        assert_eq!(factorial(Decimal::MAX), Err(Overflow));
    }
}
