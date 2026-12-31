use std::f64::consts::PI;

use crate::calc::AngleUnit;

use super::GraphError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Function {
    Sin,
    Cos,
    Tan,
    Sec,
    Csc,
    Cot,
    Asin,
    Acos,
    Atan,
    Asec,
    Acsc,
    Acot,
    Sinh,
    Cosh,
    Tanh,
    Asinh,
    Acosh,
    Atanh,
    Sqrt,
    Cbrt,
    Abs,
    Floor,
    Ceil,
    Ln,
    Log,
    Log2,
    Log10,
    Exp,
    Exp2,
    Exp10,
    Min,
    Max,
    Root,
}

impl Function {
    pub(super) fn from_name(name: &str) -> Option<Self> {
        match name {
            "sin" => Some(Function::Sin),
            "cos" => Some(Function::Cos),
            "tan" => Some(Function::Tan),
            "sec" => Some(Function::Sec),
            "csc" => Some(Function::Csc),
            "cot" => Some(Function::Cot),
            "asin" => Some(Function::Asin),
            "acos" => Some(Function::Acos),
            "atan" => Some(Function::Atan),
            "asec" => Some(Function::Asec),
            "acsc" => Some(Function::Acsc),
            "acot" => Some(Function::Acot),
            "sinh" => Some(Function::Sinh),
            "cosh" => Some(Function::Cosh),
            "tanh" => Some(Function::Tanh),
            "asinh" => Some(Function::Asinh),
            "acosh" => Some(Function::Acosh),
            "atanh" => Some(Function::Atanh),
            "sqrt" => Some(Function::Sqrt),
            "cbrt" => Some(Function::Cbrt),
            "abs" => Some(Function::Abs),
            "floor" => Some(Function::Floor),
            "ceil" | "ceiling" => Some(Function::Ceil),
            "ln" => Some(Function::Ln),
            "log" => Some(Function::Log),
            "log2" => Some(Function::Log2),
            "log10" => Some(Function::Log10),
            "exp" => Some(Function::Exp),
            "exp2" => Some(Function::Exp2),
            "exp10" => Some(Function::Exp10),
            "min" => Some(Function::Min),
            "max" => Some(Function::Max),
            "root" => Some(Function::Root),
            _ => None,
        }
    }

    pub(super) fn validate_arity(self, name: &str, count: usize) -> Result<(), GraphError> {
        match self {
            Function::Log if count == 1 || count == 2 => Ok(()),
            Function::Min | Function::Max | Function::Root if count == 2 => Ok(()),
            Function::Min | Function::Max | Function::Root => Err(GraphError::Parse(format!(
                "function '{name}' expects 2 argument(s), got {count}"
            ))),
            Function::Log => Err(GraphError::Parse(format!(
                "function '{name}' expects 1 or 2 argument(s), got {count}"
            ))),
            _ if count == 1 => Ok(()),
            _ => Err(GraphError::Parse(format!(
                "function '{name}' expects 1 argument(s), got {count}"
            ))),
        }
    }
}

pub(super) fn eval_function(
    function: Function,
    args: &[f64],
    angle_unit: AngleUnit,
) -> Result<f64, GraphError> {
    let value = match function {
        Function::Sin => to_radians(args[0], angle_unit).sin(),
        Function::Cos => to_radians(args[0], angle_unit).cos(),
        Function::Tan => to_radians(args[0], angle_unit).tan(),
        Function::Sec => reciprocal(to_radians(args[0], angle_unit).cos(), "secant")?,
        Function::Csc => reciprocal(to_radians(args[0], angle_unit).sin(), "cosecant")?,
        Function::Cot => {
            let sin = to_radians(args[0], angle_unit).sin();
            if sin == 0.0 {
                return Err(GraphError::DivisionByZero);
            }
            to_radians(args[0], angle_unit).cos() / sin
        }
        Function::Asin => from_radians(check_unit_range(args[0], "asin")?.asin(), angle_unit),
        Function::Acos => from_radians(check_unit_range(args[0], "acos")?.acos(), angle_unit),
        Function::Atan => from_radians(args[0].atan(), angle_unit),
        Function::Asec => {
            let reciprocal = reciprocal(args[0], "asec")?;
            from_radians(check_unit_range(reciprocal, "asec")?.acos(), angle_unit)
        }
        Function::Acsc => {
            let reciprocal = reciprocal(args[0], "acsc")?;
            from_radians(check_unit_range(reciprocal, "acsc")?.asin(), angle_unit)
        }
        Function::Acot => {
            let value = if args[0] == 0.0 {
                PI / 2.0
            } else {
                (1.0 / args[0]).atan()
            };
            from_radians(value, angle_unit)
        }
        Function::Sinh => args[0].sinh(),
        Function::Cosh => args[0].cosh(),
        Function::Tanh => args[0].tanh(),
        Function::Asinh => args[0].asinh(),
        Function::Acosh => {
            if args[0] < 1.0 {
                return Err(GraphError::Domain(
                    "acosh requires an argument of at least 1".to_string(),
                ));
            }
            args[0].acosh()
        }
        Function::Atanh => {
            if !(-1.0..1.0).contains(&args[0]) {
                return Err(GraphError::Domain(
                    "atanh requires an argument between -1 and 1".to_string(),
                ));
            }
            args[0].atanh()
        }
        Function::Sqrt => {
            if args[0] < 0.0 {
                return Err(GraphError::Domain(
                    "square root of a negative number".to_string(),
                ));
            }
            args[0].sqrt()
        }
        Function::Cbrt => args[0].cbrt(),
        Function::Abs => args[0].abs(),
        Function::Floor => args[0].floor(),
        Function::Ceil => args[0].ceil(),
        Function::Ln => {
            if args[0] <= 0.0 {
                return Err(GraphError::Domain(
                    "natural logarithm requires a positive argument".to_string(),
                ));
            }
            args[0].ln()
        }
        Function::Log => {
            let base = if args.len() == 2 { Some(args[1]) } else { None };
            log_with_base(args[0], base.unwrap_or(10.0), "log")?
        }
        Function::Log2 => log_with_base(args[0], 2.0, "log2")?,
        Function::Log10 => log_with_base(args[0], 10.0, "log10")?,
        Function::Exp => args[0].exp(),
        Function::Exp2 => 2.0_f64.powf(args[0]),
        Function::Exp10 => 10.0_f64.powf(args[0]),
        Function::Min => args[0].min(args[1]),
        Function::Max => args[0].max(args[1]),
        Function::Root => root(args[0], args[1])?,
    };
    check_finite(value)
}

fn reciprocal(value: f64, name: &str) -> Result<f64, GraphError> {
    if value == 0.0 {
        return Err(GraphError::Domain(format!(
            "{name} is undefined where its denominator is zero"
        )));
    }
    Ok(1.0 / value)
}

fn log_with_base(value: f64, base: f64, name: &str) -> Result<f64, GraphError> {
    if value <= 0.0 {
        return Err(GraphError::Domain(format!(
            "{name} requires a positive argument"
        )));
    }
    if base <= 0.0 || base == 1.0 {
        return Err(GraphError::Domain(
            "logarithm base must be positive and not 1".to_string(),
        ));
    }
    Ok(value.ln() / base.ln())
}

fn root(value: f64, degree: f64) -> Result<f64, GraphError> {
    if degree == 0.0 {
        return Err(GraphError::DivisionByZero);
    }
    if value < 0.0 {
        let odd_integer = degree.fract() == 0.0 && (degree.abs() % 2.0) == 1.0;
        if !odd_integer {
            return Err(GraphError::Domain(
                "even roots require a non-negative argument".to_string(),
            ));
        }
        return Ok(-(-value).powf(1.0 / degree));
    }
    Ok(value.powf(1.0 / degree))
}

fn check_unit_range(value: f64, name: &str) -> Result<f64, GraphError> {
    if !(-1.0..=1.0).contains(&value) {
        return Err(GraphError::Domain(format!(
            "{name} requires an argument between -1 and 1"
        )));
    }
    Ok(value)
}

pub(super) fn to_radians(value: f64, angle_unit: AngleUnit) -> f64 {
    match angle_unit {
        AngleUnit::Radians => value,
        AngleUnit::Degrees => value * PI / 180.0,
        AngleUnit::Gradians => value * PI / 200.0,
    }
}

fn from_radians(value: f64, angle_unit: AngleUnit) -> f64 {
    match angle_unit {
        AngleUnit::Radians => value,
        AngleUnit::Degrees => value * 180.0 / PI,
        AngleUnit::Gradians => value * 200.0 / PI,
    }
}

fn check_finite(value: f64) -> Result<f64, GraphError> {
    if value.is_nan() {
        Err(GraphError::Domain("result is undefined".to_string()))
    } else if value.is_infinite() {
        Err(GraphError::NonFinite)
    } else {
        Ok(value)
    }
}
