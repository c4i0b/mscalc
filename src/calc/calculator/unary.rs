use rust_decimal::{Decimal, MathematicalOps};

use super::{Action, CalcError, Calculator};

impl Calculator {
    pub(super) fn unary(&mut self, action: Action) {
        let operand = self.value();
        let computed = match action {
            Action::SquareRoot if operand < Decimal::ZERO => {
                self.set_error(CalcError::InvalidInput);
                return;
            }
            Action::SquareRoot => operand.sqrt().ok_or(CalcError::Overflow),
            Action::Square => operand.checked_mul(operand).ok_or(CalcError::Overflow),
            Action::Reciprocal if operand.is_zero() => Err(CalcError::DivideByZero),
            Action::Reciprocal => Decimal::ONE.checked_div(operand).ok_or(CalcError::Overflow),
            _ => unreachable!(),
        };
        match computed {
            Ok(value) => {
                self.clear_completed_expression();
                self.finish_result(value);
            }
            Err(error) => self.set_error(error),
        }
    }

    pub(super) fn set_error(&mut self, error: CalcError) {
        self.reset();
        self.error = Some(error);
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
    fn errors_percent_and_unary() {
        let calculator = run(&[Digit(5), Divide, Digit(0), Equals]);
        assert_eq!(calculator.display(), "Cannot divide by zero");
        assert_eq!(calculator.error(), Some(CalcError::DivideByZero));
        let mut actions = vec![Digit(9); 16];
        actions.push(Square);
        let mut calculator = run(&actions);
        assert_eq!(calculator.display(), "Overflow");
        assert_eq!(calculator.error(), Some(CalcError::Overflow));
        calculator.handle(Add);
        assert_eq!(calculator.error(), Some(CalcError::Overflow));
        calculator.handle(Digit(7));
        assert_eq!(calculator.error(), Some(CalcError::Overflow));
        assert_eq!(calculator.display(), "Overflow");
        for action in [ClearEntry, Clear] {
            let mut cleared = calculator.clone();
            cleared.handle(action);
            assert_eq!(cleared.error(), None);
            assert_eq!(cleared.display(), "0");
        }
        let calculator = then(calculator, &[Clear, Digit(7)]);
        assert_eq!(calculator.error(), None);
        assert_eq!(calculator.display(), "7");
        assert_eq!(calculator.expression(), "");
        let calculator = run(&[Digit(1), Divide, Digit(0), Equals, Decimal]);
        assert_eq!(calculator.display(), "Cannot divide by zero");
        assert_eq!(calculator.error(), Some(CalcError::DivideByZero));
        let calculator = then(calculator, &[Clear]);
        assert_eq!(calculator.display(), "0");
        for action in [ClearEntry, Clear] {
            let mut calculator = run(&[Digit(1), Divide, Digit(0), Equals]);
            calculator.handle(action);
            assert_eq!(calculator.display(), "0");
            assert_eq!(calculator.error(), None);
        }
        let calculator = run(&[Digit(5), Digit(0), Add, Digit(1), Digit(0), Percent]);
        assert_eq!(calculator.display(), "5");
        assert_eq!(calculator.expression(), "50 + ");
        let calculator = then(calculator, &[Equals]);
        assert_eq!(calculator.display(), "55");
        assert_eq!(calculator.expression(), "50 + 5 =");
        for (op, expected) in [(Subtract, "45"), (Multiply, "5"), (Divide, "500")] {
            let actions = [Digit(5), Digit(0), op, Digit(1), Digit(0), Percent, Equals];
            assert_eq!(run(&actions).display(), expected);
        }
        assert_eq!(run(&[Digit(5), Digit(0), Percent]).display(), "0.5");
        assert_eq!(run(&[Digit(9), SquareRoot]).display(), "3");
        let calculator = run(&[Decimal, Digit(2), Digit(5), SquareRoot]);
        assert_eq!(calculator.display(), "0.5");
        assert_eq!(run(&[Digit(5), Square]).display(), "25");
        assert_eq!(run(&[Digit(4), Reciprocal]).display(), "0.25");
        let calculator = run(&[Digit(9), ToggleSign, SquareRoot]);
        assert_eq!(calculator.display(), "Invalid input");
        assert_eq!(calculator.error(), Some(CalcError::InvalidInput));
        let calculator = run(&[Digit(0), Reciprocal]);
        assert_eq!(calculator.display(), "Cannot divide by zero");
        assert_eq!(calculator.error(), Some(CalcError::DivideByZero));
        let calculator = run(&[Digit(2), Add, Digit(9), SquareRoot]);
        assert_eq!(calculator.display(), "3");
        assert_eq!(calculator.expression(), "2 + ");
        let calculator = then(calculator, &[Equals]);
        assert_eq!(calculator.display(), "5");
        assert_eq!(calculator.expression(), "2 + 3 =");
    }

    #[test]
    fn unary_on_results_and_pending_operands() {
        assert_eq!(run(&[Digit(0), SquareRoot]).display(), "0");
        assert_eq!(run(&[Digit(4), ToggleSign, Reciprocal]).display(), "-0.25");
        assert_eq!(run(&[Digit(9), ToggleSign, Square]).display(), "81");
        let calculator = run(&[
            Digit(2),
            Add,
            Digit(9),
            SquareRoot,
            Multiply,
            Digit(4),
            Equals,
        ]);
        assert_eq!(calculator.display(), "20");
        assert_eq!(calculator.expression(), "5 × 4 =");

        let calculator = run(&[Digit(2), Add, Digit(2), Equals, SquareRoot]);
        assert_eq!(calculator.display(), "2");
        assert_eq!(calculator.expression(), "");
        let calculator = run(&[Digit(2), Add, Digit(3), Equals, SquareRoot]);
        assert_eq!(calculator.display(), "2.23606797749979");
        assert_eq!(calculator.expression(), "");
        let calculator = run(&[Digit(2), Add, Digit(3), Equals, Percent]);
        assert_eq!(calculator.display(), "0.05");
        assert_eq!(calculator.expression(), "");
        let calculator = run(&[Digit(2), Add, Digit(9), SquareRoot, ToggleSign, Equals]);
        assert_eq!(calculator.display(), "-1");
        assert_eq!(calculator.expression(), "2 + -3 =");
    }

    #[test]
    fn error_state_ignores_non_recovery_actions() {
        let error = run(&[Digit(1), Divide, Digit(0), Equals]);
        for action in [
            Add,
            Subtract,
            Multiply,
            Divide,
            Equals,
            Percent,
            SquareRoot,
            Square,
            Reciprocal,
            ToggleSign,
            Backspace,
            Digit(10),
            Decimal,
            MemoryStore,
            MemoryRecall,
            MemoryAdd,
            MemorySubtract,
        ] {
            let calculator = then(error.clone(), &[action]);
            assert_eq!(calculator.error(), Some(CalcError::DivideByZero));
            assert_eq!(calculator.display(), "Cannot divide by zero");
        }
    }
}
