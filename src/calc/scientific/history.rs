use rust_decimal::Decimal;

use super::super::calculator::HistoryEntry;
use super::super::format::{FormatOptions, format_decimal};
use super::Scientific;
use super::tokens::{Token, render_tokens};

impl Scientific {
    pub fn history(&self) -> &[HistoryEntry] {
        self.history.entries()
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
    }

    pub fn delete_history_entry(&mut self, index: usize) {
        self.history.delete(index);
    }

    pub fn recall_history(&mut self, index: usize) {
        let Some(value) = self.history.value(index) else {
            return;
        };
        if self.error.is_some() {
            self.reset();
        }
        self.recall_value(value);
    }

    pub(super) fn record_history(&mut self, expression: String, value: Decimal) {
        let result = format_decimal(value, self.format);
        self.history.record(expression, result, value);
    }
}

pub(super) fn is_plain_literal(tokens: &[Token], result: Decimal, format: FormatOptions) -> bool {
    matches!(tokens, [Token::Value(_, text)] if *text == format_decimal(result, format))
}

pub(super) fn history_expression(tokens: &[Token]) -> String {
    format!("{} =", render_tokens(tokens))
}

#[cfg(test)]
mod tests {
    use super::super::super::Action::*;
    use super::super::super::format::FormatOptions;
    use super::super::super::{Action, CalcError, Scientific};

    fn plain() -> Scientific {
        Scientific::with_format(FormatOptions {
            grouping: false,
            ..FormatOptions::default()
        })
    }

    fn run(scientific: &mut Scientific, actions: &[Action]) {
        for &action in actions {
            scientific.handle(action);
        }
    }

    #[test]
    fn records_completed_expressions_newest_first() {
        let mut calc = plain();
        run(&mut calc, &[Digit(2), Add, Digit(3), Equals]);
        assert_eq!(calc.history().len(), 1);
        assert_eq!(calc.history()[0].expression, "2 + 3 =");
        assert_eq!(calc.history()[0].result, "5");
        run(&mut calc, &[Digit(9), SquareRoot, Add, Digit(1), Equals]);
        assert_eq!(calc.history()[0].expression, "√(9) + 1 =");
        assert_eq!(calc.history()[0].result, "4");
        assert_eq!(calc.history()[1].expression, "2 + 3 =");
        run(&mut calc, &[Digit(5), Equals]);
        assert_eq!(calc.history().len(), 2);
        run(&mut calc, &[Digit(1), Divide, Digit(0), Equals]);
        assert_eq!(calc.error(), Some(CalcError::DivideByZero));
        assert_eq!(calc.history().len(), 2);
        calc.handle(Clear);
        assert_eq!(calc.history().len(), 2);
        calc.handle(ClearHistory);
        assert!(calc.history().is_empty());
    }

    #[test]
    fn history_caps_at_twenty_and_recalls_value() {
        let mut calc = plain();
        for n in 0..25u8 {
            run(&mut calc, &[Digit(1), Add, Digit(n % 9 + 1), Equals]);
        }
        assert_eq!(calc.history().len(), 20);
        assert_eq!(calc.history()[0].expression, "1 + 7 =");
        assert_eq!(calc.history()[19].expression, "1 + 6 =");
        assert_eq!(calc.display(), "8");
        calc.recall_history(0);
        assert_eq!(calc.display(), "8");
        assert_eq!(calc.expression(), "");
        run(&mut calc, &[Subtract, Digit(2), Equals]);
        assert_eq!(calc.display(), "6");
        let before = calc.clone();
        calc.recall_history(99);
        assert_eq!(calc, before);
    }

    #[test]
    fn recalls_history_into_pending_operand() {
        let mut calc = plain();
        run(&mut calc, &[Digit(4), Add, Digit(4), Equals]);
        run(&mut calc, &[Digit(2), Add]);
        calc.recall_history(0);
        assert_eq!(calc.expression(), "2 + 8");
        calc.handle(Equals);
        assert_eq!(calc.display(), "10");
    }
}
