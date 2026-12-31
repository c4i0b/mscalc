use crate::calc::AngleUnit;

use super::GraphError;
use super::expr::{BinaryOp, Expr};
use super::functions::eval_function;

impl Expr {
    pub(super) fn evaluate(
        &self,
        x: f64,
        y: f64,
        angle_unit: AngleUnit,
    ) -> Result<f64, GraphError> {
        let value = match self {
            Expr::Number(value) => *value,
            Expr::Variable => x,
            Expr::VariableY => y,
            Expr::Neg(inner) => -inner.evaluate(x, y, angle_unit)?,
            Expr::Binary(op, left, right) => {
                let left = left.evaluate(x, y, angle_unit)?;
                let right = right.evaluate(x, y, angle_unit)?;
                match op {
                    BinaryOp::Add => left + right,
                    BinaryOp::Sub => left - right,
                    BinaryOp::Mul => left * right,
                    BinaryOp::Div => {
                        if right == 0.0 {
                            return Err(GraphError::DivisionByZero);
                        }
                        left / right
                    }
                    BinaryOp::Pow => left.powf(right),
                }
            }
            Expr::Compare(op, left, right) => {
                let left = left.evaluate(x, y, angle_unit)?;
                let right = right.evaluate(x, y, angle_unit)?;
                if op.holds(left, right) { 1.0 } else { 0.0 }
            }
            Expr::Equal(left, right) => {
                let left = left.evaluate(x, y, angle_unit)?;
                let right = right.evaluate(x, y, angle_unit)?;
                left - right
            }
            Expr::Call(function, args) => {
                if args.len() > 2 {
                    return Err(GraphError::Parse(format!(
                        "function expects at most 2 arguments, got {}",
                        args.len()
                    )));
                }
                let mut values = [0.0_f64; 2];
                for (slot, arg) in values.iter_mut().zip(args) {
                    *slot = arg.evaluate(x, y, angle_unit)?;
                }
                eval_function(*function, &values[..args.len()], angle_unit)?
            }
        };
        check_finite(value)
    }

    pub(super) fn comparison_holds(
        &self,
        x: f64,
        angle_unit: AngleUnit,
    ) -> Result<bool, GraphError> {
        match self {
            Expr::Compare(op, left, right) => {
                let left = left.evaluate(x, 0.0, angle_unit)?;
                let right = right.evaluate(x, 0.0, angle_unit)?;
                Ok(op.holds(left, right))
            }
            other => Ok(other.evaluate(x, 0.0, angle_unit)? != 0.0),
        }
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
