use rust_decimal::Decimal;

use super::{CalcError, Calculator};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
}

impl BinaryOp {
    pub(super) fn symbol(self) -> &'static str {
        ["+", "-", "×", "÷"][self as usize]
    }
}

impl Calculator {
    pub(super) fn apply_operator(&mut self, op: BinaryOp) {
        if self.awaiting_operand
            && let Some((_, acc)) = self.pending
        {
            self.pending = Some((op, acc));
            self.current = acc;
            self.typing = false;
            self.entry = "0".to_string();
            self.expression = format!("{} {} ", self.format_value(acc), op.symbol());
            return;
        }
        if let Some((pending, acc)) = self.pending {
            let operand = self.value();
            match Self::apply_op(acc, pending, operand) {
                Ok(result) => self.start_pending(result, op),
                Err(error) => self.set_error(error),
            }
            return;
        }
        let value = self.value();
        self.start_pending(value, op);
    }

    fn start_pending(&mut self, value: Decimal, op: BinaryOp) {
        self.pending = Some((op, value));
        self.awaiting_operand = true;
        self.current = value;
        self.typing = false;
        self.entry = "0".to_string();
        self.last = None;
        self.expression = format!("{} {} ", self.format_value(value), op.symbol());
    }

    pub(super) fn finish_result(&mut self, value: Decimal) {
        self.current = value;
        self.typing = false;
        self.entry = "0".to_string();
        self.awaiting_operand = false;
        self.last = None;
    }

    pub(super) fn clear_completed_expression(&mut self) {
        if self.pending.is_none() && self.expression.ends_with('=') {
            self.expression.clear();
        }
    }

    pub(super) fn equals(&mut self) {
        let operands = if let Some((op, acc)) = self.pending {
            Some((acc, op, self.value()))
        } else {
            self.last.map(|(op, operand)| (self.value(), op, operand))
        };
        let Some((left, op, operand)) = operands else {
            let value = self.value();
            self.current = value;
            self.typing = false;
            self.entry = "0".to_string();
            self.expression = format!("{} =", self.format_value(value));
            return;
        };
        match Self::apply_op(left, op, operand) {
            Ok(result) => {
                let expression = format!(
                    "{} {} {} =",
                    self.format_value(left),
                    op.symbol(),
                    self.format_value(operand)
                );
                self.expression = expression.clone();
                self.current = result;
                self.typing = false;
                self.entry = "0".to_string();
                self.pending = None;
                self.awaiting_operand = false;
                self.last = Some((op, operand));
                self.record_history(expression, result);
            }
            Err(error) => self.set_error(error),
        }
    }

    pub(super) fn percent(&mut self) {
        let operand = self.value();
        let computed = match self.pending {
            Some((BinaryOp::Add | BinaryOp::Subtract, acc)) => acc
                .checked_mul(operand)
                .and_then(|value| value.checked_div(Decimal::from(100))),
            _ => operand.checked_div(Decimal::from(100)),
        };
        match computed {
            Some(value) => {
                self.clear_completed_expression();
                self.finish_result(value);
            }
            None => self.set_error(CalcError::Overflow),
        }
    }

    pub(super) fn apply_op(
        left: Decimal,
        op: BinaryOp,
        right: Decimal,
    ) -> Result<Decimal, CalcError> {
        if op == BinaryOp::Divide && right.is_zero() {
            return Err(if left.is_zero() {
                CalcError::UndefinedResult
            } else {
                CalcError::DivideByZero
            });
        }
        let result = match op {
            BinaryOp::Add => left.checked_add(right),
            BinaryOp::Subtract => left.checked_sub(right),
            BinaryOp::Multiply => left.checked_mul(right),
            BinaryOp::Divide => left.checked_div(right),
        };
        result.ok_or(CalcError::Overflow)
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::format::FormatOptions;
    use super::super::Action;
    use super::super::Action::*;
    use super::*;

    fn calc() -> Calculator {
        Calculator::with_format(FormatOptions {
            grouping: false,
            ..FormatOptions::default()
        })
    }

    fn run(actions: &[Action]) -> Calculator {
        actions.iter().fold(calc(), |mut c, &action| {
            c.handle(action);
            c
        })
    }

    fn then(mut calculator: Calculator, actions: &[Action]) -> Calculator {
        for &action in actions {
            calculator.handle(action);
        }
        calculator
    }

    #[test]
    fn operations_equals_and_expressions() {
        let calculator = run(&[Digit(1), Digit(2), Add, Digit(3), Equals]);
        assert_eq!(calculator.display(), "15");
        assert_eq!(run(&[Digit(7), Subtract, Digit(2), Equals]).display(), "5");
        assert_eq!(run(&[Digit(6), Multiply, Digit(7), Equals]).display(), "42");
        assert_eq!(run(&[Digit(8), Divide, Digit(2), Equals]).display(), "4");
        let decimal = [Digit(3), Decimal, Digit(5), Multiply, Digit(2), Equals];
        assert_eq!(run(&decimal).display(), "7");
        let calculator = run(&[Digit(2), Add, Digit(3), Multiply, Digit(4), Equals]);
        assert_eq!(calculator.display(), "20");
        assert_eq!(calculator.expression(), "5 × 4 =");
        let calculator = run(&[Digit(1), Digit(2), Add, Digit(3), Add]);
        assert_eq!(calculator.display(), "15");
        assert_eq!(calculator.expression(), "15 + ");
        let calculator = run(&[Digit(5), Add, Multiply, Digit(2), Equals]);
        assert_eq!(calculator.display(), "10");
        assert_eq!(calculator.expression(), "5 × 2 =");
        let calculator = run(&[Digit(2), Add, Digit(3), Equals]);
        assert_eq!(calculator.display(), "5");
        assert_eq!(calculator.expression(), "2 + 3 =");
        let calculator = then(calculator, &[Equals]);
        assert_eq!(calculator.display(), "8");
        assert_eq!(calculator.expression(), "5 + 3 =");
        assert_eq!(then(calculator, &[Equals]).display(), "11");
        assert_eq!(run(&[Digit(5), Add, Equals]).display(), "10");
        let mut calculator = run(&[Digit(1), Digit(2)]);
        assert_eq!(calculator.expression(), "");
        calculator.handle(Add);
        assert_eq!(calculator.expression(), "12 + ");
        calculator.handle(Digit(3));
        assert_eq!(calculator.expression(), "12 + ");
        calculator.handle(Equals);
        assert_eq!(calculator.expression(), "12 + 3 =");
        calculator.handle(Digit(4));
        assert_eq!(calculator.display(), "4");
        assert_eq!(calculator.expression(), "");
        let calculator = run(&[Digit(8), Subtract, Digit(3), Equals]);
        assert_eq!(calculator.expression(), "8 - 3 =");
        assert_eq!(run(&[Digit(8), Multiply]).expression(), "8 × ");
        assert_eq!(run(&[Digit(8), Divide]).expression(), "8 ÷ ");
    }

    #[test]
    fn clear_entry_and_backspace_preserve_awaiting_operand() {
        let calculator = run(&[Digit(5), Multiply, ClearEntry, Add, Digit(2), Equals]);
        assert_eq!(calculator.display(), "7");
        assert_eq!(calculator.expression(), "5 + 2 =");

        let calculator = run(&[Digit(5), Multiply, Backspace, Add, Digit(2), Equals]);
        assert_eq!(calculator.display(), "7");
        assert_eq!(calculator.expression(), "5 + 2 =");

        let calculator = run(&[Digit(5), Add, ClearEntry, Equals]);
        assert_eq!(calculator.display(), "5");
        assert_eq!(calculator.expression(), "5 + 0 =");

        let calculator = run(&[Digit(5), Add, Digit(9), ClearEntry, Digit(2), Equals]);
        assert_eq!(calculator.display(), "7");
        assert_eq!(calculator.expression(), "5 + 2 =");
    }
}
