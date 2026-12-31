use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use rust_decimal::{Decimal, MathematicalOps};

use super::super::calculator::Action;
use super::super::calculator::CalcError::{self, DivideByZero, InvalidInput, Overflow};
use super::convert::{decimal_degrees_to_dms_numeric, dms_numeric_to_decimal};
use super::unary::trig;
use super::{AngleUnit, ScientificAction};

pub(super) fn apply_extra_unary(
    action: ScientificAction,
    operand: Decimal,
    angle_unit: AngleUnit,
) -> Result<Decimal, CalcError> {
    match action {
        ScientificAction::Cube => operand
            .checked_mul(operand)
            .and_then(|square| square.checked_mul(operand))
            .ok_or(Overflow),
        ScientificAction::Cbrt => cbrt(operand),
        ScientificAction::TwoPow => Decimal::from(2).checked_powd(operand).ok_or(Overflow),
        ScientificAction::Sinh
        | ScientificAction::Cosh
        | ScientificAction::Tanh
        | ScientificAction::Sech
        | ScientificAction::Csch
        | ScientificAction::Coth => hyperbolic(action, operand),
        ScientificAction::Asin
        | ScientificAction::Acos
        | ScientificAction::Atan
        | ScientificAction::Asec
        | ScientificAction::Acsc
        | ScientificAction::Acot => inverse_trig(action, operand, angle_unit),
        ScientificAction::Asinh
        | ScientificAction::Acosh
        | ScientificAction::Atanh
        | ScientificAction::Asech
        | ScientificAction::Acsch
        | ScientificAction::Acoth => inverse_hyperbolic(action, operand),
        ScientificAction::Floor => Ok(operand.floor()),
        ScientificAction::Ceil => Ok(operand.ceil()),
        ScientificAction::Sec | ScientificAction::Csc | ScientificAction::Cot => {
            reciprocal_trig(action, operand, angle_unit)
        }
        ScientificAction::DmsConvert => Ok(decimal_degrees_to_dms_numeric(operand)),
        ScientificAction::Degrees => dms_numeric_to_decimal(operand),
        ScientificAction::YRoot
        | ScientificAction::LogBase
        | ScientificAction::Rand
        | ScientificAction::Dms
        | ScientificAction::Fe => unreachable!(),
    }
}

pub(super) fn format_extra_unary(action: ScientificAction, argument: &str) -> String {
    match action {
        ScientificAction::Cube => format!("cube({argument})"),
        ScientificAction::Cbrt => format!("³√({argument})"),
        ScientificAction::TwoPow => format!("2^({argument})"),
        ScientificAction::Sinh => format!("sinh({argument})"),
        ScientificAction::Cosh => format!("cosh({argument})"),
        ScientificAction::Tanh => format!("tanh({argument})"),
        ScientificAction::Asin => format!("asin({argument})"),
        ScientificAction::Acos => format!("acos({argument})"),
        ScientificAction::Atan => format!("atan({argument})"),
        ScientificAction::Asinh => format!("asinh({argument})"),
        ScientificAction::Acosh => format!("acosh({argument})"),
        ScientificAction::Atanh => format!("atanh({argument})"),
        ScientificAction::Floor => format!("floor({argument})"),
        ScientificAction::Ceil => format!("ceil({argument})"),
        ScientificAction::Sec => format!("sec({argument})"),
        ScientificAction::Csc => format!("csc({argument})"),
        ScientificAction::Cot => format!("cot({argument})"),
        ScientificAction::Asec => format!("asec({argument})"),
        ScientificAction::Acsc => format!("acsc({argument})"),
        ScientificAction::Acot => format!("acot({argument})"),
        ScientificAction::Sech => format!("sech({argument})"),
        ScientificAction::Csch => format!("csch({argument})"),
        ScientificAction::Coth => format!("coth({argument})"),
        ScientificAction::Asech => format!("asech({argument})"),
        ScientificAction::Acsch => format!("acsch({argument})"),
        ScientificAction::Acoth => format!("acoth({argument})"),
        ScientificAction::DmsConvert => format!("dms({argument})"),
        ScientificAction::Degrees => format!("degrees({argument})"),
        ScientificAction::YRoot
        | ScientificAction::LogBase
        | ScientificAction::Rand
        | ScientificAction::Dms
        | ScientificAction::Fe => unreachable!(),
    }
}

fn reciprocal_trig(
    action: ScientificAction,
    operand: Decimal,
    angle_unit: AngleUnit,
) -> Result<Decimal, CalcError> {
    let value = match action {
        ScientificAction::Sec => {
            let cos = trig(Action::Cos, operand, angle_unit)?;
            Decimal::ONE.checked_div(cos).ok_or(DivideByZero)?
        }
        ScientificAction::Csc => {
            let sin = trig(Action::Sin, operand, angle_unit)?;
            Decimal::ONE.checked_div(sin).ok_or(DivideByZero)?
        }
        ScientificAction::Cot => {
            let sin = trig(Action::Sin, operand, angle_unit)?;
            let cos = trig(Action::Cos, operand, angle_unit)?;
            cos.checked_div(sin).ok_or(DivideByZero)?
        }
        _ => unreachable!(),
    };
    Ok(snap_near_integer(value))
}

pub(super) fn y_root(left: Decimal, right: Decimal) -> Result<Decimal, CalcError> {
    if right.is_zero() {
        return Err(DivideByZero);
    }
    if left.is_zero() {
        return if right.is_sign_negative() {
            Err(DivideByZero)
        } else {
            Ok(Decimal::ZERO)
        };
    }
    let exponent = Decimal::ONE.checked_div(right).ok_or(Overflow)?;
    if left.is_sign_negative() {
        if !is_odd_integer(right) {
            return Err(InvalidInput);
        }
        let magnitude = left.abs().checked_powd(exponent).ok_or(Overflow)?;
        return Ok(-snap_near_integer(magnitude));
    }
    left.checked_powd(exponent)
        .map(snap_near_integer)
        .ok_or(Overflow)
}

pub(super) fn log_base(argument: Decimal, base: Decimal) -> Result<Decimal, CalcError> {
    if argument <= Decimal::ZERO || base <= Decimal::ZERO {
        return Err(InvalidInput);
    }
    if base == Decimal::ONE {
        return Err(DivideByZero);
    }
    let numerator = argument.checked_ln().ok_or(InvalidInput)?;
    let denominator = base.checked_ln().ok_or(InvalidInput)?;
    numerator
        .checked_div(denominator)
        .map(snap_near_integer)
        .ok_or(Overflow)
}

fn snap_near_integer(value: Decimal) -> Decimal {
    let rounded = value.round();
    if (value - rounded).abs() < Decimal::new(1, 24) {
        rounded
    } else {
        value
    }
}

fn is_odd_integer(value: Decimal) -> bool {
    if !value.fract().is_zero() {
        return false;
    }
    value
        .abs()
        .checked_rem(Decimal::from(2))
        .is_some_and(|remainder| remainder == Decimal::ONE)
}

fn cbrt(operand: Decimal) -> Result<Decimal, CalcError> {
    if operand.is_zero() {
        return Ok(Decimal::ZERO);
    }
    let negative = operand.is_sign_negative();
    let value = operand.abs();
    let seed = value.to_f64().ok_or(Overflow)?.cbrt();
    let mut guess = Decimal::from_f64(seed).ok_or(Overflow)?;
    if guess.is_zero() {
        guess = value;
    }
    for _ in 0..64 {
        let square = guess.checked_mul(guess).ok_or(Overflow)?;
        let quotient = value.checked_div(square).ok_or(Overflow)?;
        let next = guess
            .checked_mul(Decimal::from(2))
            .and_then(|twice| twice.checked_add(quotient))
            .and_then(|total| total.checked_div(Decimal::from(3)))
            .ok_or(Overflow)?;
        if next == guess {
            break;
        }
        guess = next;
    }
    Ok(if negative { -guess } else { guess })
}

fn hyperbolic(action: ScientificAction, operand: Decimal) -> Result<Decimal, CalcError> {
    let value = operand.to_f64().ok_or(Overflow)?;
    let sinh = value.sinh();
    let cosh = value.cosh();
    let result = match action {
        ScientificAction::Sinh => sinh,
        ScientificAction::Cosh => cosh,
        ScientificAction::Tanh => value.tanh(),
        ScientificAction::Sech => {
            if cosh == 0.0 {
                return Err(DivideByZero);
            }
            1.0 / cosh
        }
        ScientificAction::Csch => {
            if sinh == 0.0 {
                return Err(DivideByZero);
            }
            1.0 / sinh
        }
        ScientificAction::Coth => {
            if sinh == 0.0 {
                return Err(DivideByZero);
            }
            cosh / sinh
        }
        _ => unreachable!(),
    };
    decimal_from_f64(result)
}

fn inverse_trig(
    action: ScientificAction,
    operand: Decimal,
    angle_unit: AngleUnit,
) -> Result<Decimal, CalcError> {
    let value = operand.to_f64().ok_or(Overflow)?;
    let radians = match action {
        ScientificAction::Asin if !(-1.0..=1.0).contains(&value) => return Err(InvalidInput),
        ScientificAction::Asin => value.asin(),
        ScientificAction::Acos if !(-1.0..=1.0).contains(&value) => return Err(InvalidInput),
        ScientificAction::Acos => value.acos(),
        ScientificAction::Atan => value.atan(),
        ScientificAction::Asec | ScientificAction::Acsc if value.abs() < 1.0 => {
            return Err(InvalidInput);
        }
        ScientificAction::Asec => (1.0 / value).acos(),
        ScientificAction::Acsc => (1.0 / value).asin(),
        ScientificAction::Acot => std::f64::consts::FRAC_PI_2 - value.atan(),
        _ => unreachable!(),
    };
    let angle = match angle_unit {
        AngleUnit::Radians => radians,
        AngleUnit::Degrees => radians.to_degrees(),
        AngleUnit::Gradians => radians * 200.0 / std::f64::consts::PI,
    };
    decimal_from_f64(snap_angle(angle))
}

fn inverse_hyperbolic(action: ScientificAction, operand: Decimal) -> Result<Decimal, CalcError> {
    let value = operand.to_f64().ok_or(Overflow)?;
    let result = match action {
        ScientificAction::Asinh => value.asinh(),
        ScientificAction::Acosh if value < 1.0 => return Err(InvalidInput),
        ScientificAction::Acosh => value.acosh(),
        ScientificAction::Atanh if value <= -1.0 || value >= 1.0 => return Err(InvalidInput),
        ScientificAction::Atanh => value.atanh(),
        ScientificAction::Asech if value <= 0.0 || value > 1.0 => return Err(InvalidInput),
        ScientificAction::Asech => (1.0 / value).acosh(),
        ScientificAction::Acsch if value == 0.0 => return Err(DivideByZero),
        ScientificAction::Acsch => (1.0 / value).asinh(),
        ScientificAction::Acoth if value.abs() <= 1.0 => return Err(InvalidInput),
        ScientificAction::Acoth => (1.0 / value).atanh(),
        _ => unreachable!(),
    };
    decimal_from_f64(if result.abs() < 1e-15 { 0.0 } else { result })
}

fn snap_angle(value: f64) -> f64 {
    if value.abs() < 1e-12 {
        0.0
    } else if (value - value.round()).abs() < 1e-12 {
        value.round()
    } else {
        value
    }
}

fn decimal_from_f64(value: f64) -> Result<Decimal, CalcError> {
    if !value.is_finite() {
        return Err(Overflow);
    }
    Decimal::from_f64_retain(value).ok_or(Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn decimal(text: &str) -> Decimal {
        Decimal::from_str(text).unwrap()
    }

    #[test]
    fn y_root_and_log_base_domains() {
        assert_eq!(y_root(decimal("81"), decimal("4")), Ok(decimal("3")));
        assert_eq!(y_root(decimal("-8"), decimal("3")), Ok(decimal("-2")));
        assert_eq!(y_root(Decimal::ZERO, decimal("3")), Ok(Decimal::ZERO));
        assert_eq!(y_root(decimal("8"), Decimal::ZERO), Err(DivideByZero));
        assert_eq!(y_root(decimal("-8"), decimal("2")), Err(InvalidInput));
        assert_eq!(y_root(decimal("-8"), decimal("2.5")), Err(InvalidInput));
        assert_eq!(log_base(decimal("8"), decimal("2")), Ok(decimal("3")));
        assert_eq!(log_base(Decimal::ONE, decimal("10")), Ok(Decimal::ZERO));
        assert_eq!(log_base(decimal("0"), decimal("10")), Err(InvalidInput));
        assert_eq!(log_base(decimal("8"), Decimal::ONE), Err(DivideByZero));
        assert_eq!(log_base(decimal("8"), Decimal::ZERO), Err(InvalidInput));
    }

    #[test]
    fn cbrt_handles_signs_and_perfect_cubes() {
        assert_eq!(cbrt(Decimal::ZERO), Ok(Decimal::ZERO));
        assert_eq!(cbrt(decimal("27")), Ok(decimal("3")));
        assert_eq!(cbrt(decimal("-8")), Ok(decimal("-2")));
        assert_eq!(cbrt(decimal("0.001")), Ok(decimal("0.1")));
    }
}
