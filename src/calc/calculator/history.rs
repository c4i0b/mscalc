use rust_decimal::Decimal;

use super::Calculator;

pub const MAX_HISTORY_ENTRIES: usize = 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    pub expression: String,
    pub result: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HistoryStore {
    entries: Vec<HistoryEntry>,
    values: Vec<Decimal>,
}

impl HistoryEntry {
    pub fn text(&self) -> String {
        let expression = self.expression.trim_end_matches('=').trim_end();
        if expression.is_empty() {
            self.result.clone()
        } else {
            format!("{expression} = {}", self.result)
        }
    }
}

impl HistoryStore {
    pub fn entries(&self) -> &[HistoryEntry] {
        &self.entries
    }

    pub fn value(&self, index: usize) -> Option<Decimal> {
        self.values.get(index).copied()
    }

    pub fn record(&mut self, expression: String, result: String, value: Decimal) {
        self.entries.insert(0, HistoryEntry { expression, result });
        self.values.insert(0, value);
        self.entries.truncate(MAX_HISTORY_ENTRIES);
        self.values.truncate(MAX_HISTORY_ENTRIES);
    }

    pub fn delete(&mut self, index: usize) {
        if index < self.entries.len() {
            self.entries.remove(index);
            self.values.remove(index);
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.values.clear();
    }
}

impl Calculator {
    pub fn history(&self) -> &[HistoryEntry] {
        self.history.entries()
    }

    pub fn history_entry(&self, index: usize) -> Option<&HistoryEntry> {
        self.history.entries().get(index)
    }

    pub fn history_entry_text(&self, index: usize) -> Option<String> {
        self.history_entry(index).map(HistoryEntry::text)
    }

    pub fn history_entry_result(&self, index: usize) -> Option<String> {
        self.history_entry(index).map(|entry| entry.result.clone())
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
    }

    pub fn delete_history(&mut self, index: usize) {
        self.history.delete(index);
    }

    pub fn delete_history_entry(&mut self, index: usize) {
        self.delete_history(index);
    }

    pub fn recall_history(&mut self, index: usize) {
        let Some(value) = self.history.value(index) else {
            return;
        };
        let expression = self
            .history_entry(index)
            .map(|entry| entry.expression.clone());
        if self.error.is_some() {
            self.reset();
        }
        let has_pending = self.pending.is_some();
        self.recall_value(value);
        if !has_pending {
            self.expression = expression.unwrap_or_default();
        }
    }

    pub(super) fn record_history(&mut self, expression: String, result: Decimal) {
        let display = self.format_value(result);
        self.history.record(expression, display, result);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::format::FormatOptions;
    use super::super::Action::*;
    use super::super::{Action, CalcError, Calculator};

    fn plain() -> Calculator {
        Calculator::with_format(FormatOptions {
            grouping: false,
            ..FormatOptions::default()
        })
    }

    fn run(calculator: &mut Calculator, actions: &[Action]) {
        for &action in actions {
            calculator.handle(action);
        }
    }

    #[test]
    fn recall_history_reuses_exact_stored_result() {
        let mut calculator = plain();
        run(&mut calculator, &[Digit(1), Divide, Digit(3), Equals]);
        assert_eq!(calculator.history()[0].result, "0.3333333333333333");
        calculator.recall_history(0);
        assert_eq!(calculator.display(), "0.3333333333333333");
        assert_eq!(calculator.expression(), "1 ÷ 3 =");
        assert_eq!(
            calculator.history_entry_result(0).as_deref(),
            Some("0.3333333333333333")
        );
        run(&mut calculator, &[Multiply, Digit(3), Equals]);
        assert_eq!(calculator.display(), "1");
        assert_eq!(calculator.history().len(), 2);
        assert_eq!(calculator.history()[0].result, "1");
    }

    #[test]
    fn recall_history_fills_pending_operand_and_recovers_from_error() {
        let mut calculator = plain();
        run(&mut calculator, &[Digit(2), Add, Digit(3), Equals]);
        run(&mut calculator, &[Digit(1), Digit(0), Add]);
        calculator.recall_history(0);
        assert_eq!(calculator.display(), "5");
        assert_eq!(calculator.expression(), "10 + ");
        run(&mut calculator, &[Equals]);
        assert_eq!(calculator.display(), "15");
        assert_eq!(calculator.expression(), "10 + 5 =");

        run(&mut calculator, &[Digit(1), Divide, Digit(0), Equals]);
        assert_eq!(calculator.error(), Some(CalcError::DivideByZero));
        calculator.recall_history(1);
        assert_eq!(calculator.error(), None);
        assert_eq!(calculator.display(), "5");
        assert_eq!(calculator.expression(), "2 + 3 =");

        let before = calculator.clone();
        calculator.recall_history(99);
        assert_eq!(calculator, before);
    }

    #[test]
    fn recall_history_orders_entries_newest_to_oldest() {
        let mut calculator = plain();
        run(&mut calculator, &[Digit(2), Add, Digit(3), Equals]);
        run(&mut calculator, &[Equals]);
        calculator.recall_history(0);
        assert_eq!(calculator.display(), "8");
        calculator.recall_history(1);
        assert_eq!(calculator.display(), "5");
        let before = calculator.clone();
        calculator.recall_history(2);
        assert_eq!(calculator, before);
    }

    #[test]
    fn delete_history_entry_keeps_remaining_values_aligned() {
        let mut calculator = plain();
        run(&mut calculator, &[Digit(2), Add, Digit(3), Equals]);
        run(&mut calculator, &[Equals]);
        run(&mut calculator, &[Digit(4), Add, Digit(5), Equals]);
        assert_eq!(
            calculator.history_entry_text(0).as_deref(),
            Some("4 + 5 = 9")
        );
        calculator.delete_history_entry(1);
        assert_eq!(calculator.history().len(), 2);
        assert_eq!(
            calculator.history_entry_text(0).as_deref(),
            Some("4 + 5 = 9")
        );
        assert_eq!(
            calculator.history_entry_text(1).as_deref(),
            Some("2 + 3 = 5")
        );
        calculator.recall_history(1);
        assert_eq!(calculator.display(), "5");
        calculator.delete_history(99);
        assert_eq!(calculator.history().len(), 2);
        calculator.handle(ClearHistory);
        assert!(calculator.history().is_empty());
        assert_eq!(calculator.history_entry_text(0), None);
    }

    #[test]
    fn history_entry_text_formats_expression_and_result() {
        let entry = super::HistoryEntry {
            expression: "2 + 3 =".to_string(),
            result: "5".to_string(),
        };
        assert_eq!(entry.text(), "2 + 3 = 5");
        let bare = super::HistoryEntry {
            expression: String::new(),
            result: "5".to_string(),
        };
        assert_eq!(bare.text(), "5");
    }
}
