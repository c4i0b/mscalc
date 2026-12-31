use rust_decimal::Decimal;

use super::super::calculator::Action;
use super::super::format::format_decimal;
use super::Scientific;
use super::eval::partial_value;
use super::tokens::Token;

impl Scientific {
    pub fn memory_slots(&self) -> &[Decimal] {
        self.memory.slots()
    }

    pub fn memory(&self) -> Option<Decimal> {
        self.memory.top()
    }

    pub fn has_memory(&self) -> bool {
        self.memory.has_memory()
    }

    pub fn memory_slot_text(&self, index: usize) -> Option<String> {
        self.memory_slots()
            .get(index)
            .map(|value| format_decimal(*value, self.format))
    }

    pub fn recall_memory_slot(&mut self, index: usize) {
        if self.error.is_some() {
            return;
        }
        if let Some(value) = self.memory.recall(index) {
            self.recall_value(value);
        }
    }

    pub fn memory_add_slot(&mut self, index: usize) {
        if self.error.is_some() {
            return;
        }
        let operand = self.current_value();
        if let Err(error) = self.memory.add(index, operand) {
            self.set_error(error);
        }
    }

    pub fn memory_subtract_slot(&mut self, index: usize) {
        if self.error.is_some() {
            return;
        }
        let operand = self.current_value();
        if let Err(error) = self.memory.subtract(index, operand) {
            self.set_error(error);
        }
    }

    pub fn clear_memory_slot(&mut self, index: usize) {
        self.memory.clear_slot(index);
    }

    pub(super) fn memory_action(&mut self, action: Action) {
        match action {
            Action::MemoryClear => self.memory.clear_all(),
            Action::MemoryStore => {
                let value = self.current_value();
                self.memory.store(value);
            }
            Action::MemoryAdd => self.accumulate_memory(false),
            Action::MemorySubtract => self.accumulate_memory(true),
            Action::MemoryRecall => {
                if let Some(value) = self.memory.top() {
                    self.recall_value(value);
                }
            }
            _ => {}
        }
    }

    fn accumulate_memory(&mut self, subtract: bool) {
        let operand = self.current_value();
        let result = if subtract {
            self.memory.subtract(0, operand)
        } else {
            self.memory.add(0, operand)
        };
        if let Err(error) = result {
            self.set_error(error);
        }
    }

    pub(super) fn current_value(&self) -> Decimal {
        if self.typing {
            self.parse_entry()
        } else if self.completed {
            self.result
        } else {
            partial_value(&self.tokens).unwrap_or(Decimal::ZERO)
        }
    }

    pub(super) fn recall_value(&mut self, value: Decimal) {
        let value = if value.is_zero() {
            Decimal::ZERO
        } else {
            value.normalize()
        };
        let awaiting = matches!(self.tokens.last(), Some(Token::Op(_) | Token::LParen));
        self.dms_entry = false;
        if awaiting {
            self.entry = if value.is_zero() {
                "0".to_string()
            } else {
                value.to_string()
            };
            self.typing = true;
            self.completed = false;
            return;
        }
        self.tokens.clear();
        self.entry = "0".to_string();
        self.typing = false;
        self.completed = true;
        self.result = value;
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::Action::*;
    use super::super::super::format::FormatOptions;
    use super::super::Scientific;

    fn plain() -> Scientific {
        Scientific::with_format(FormatOptions {
            grouping: false,
            ..FormatOptions::default()
        })
    }

    fn handle(scientific: &mut Scientific, actions: &[super::super::super::Action]) {
        for &action in actions {
            scientific.handle(action);
        }
    }

    #[test]
    fn memory_actions_store_accumulate_recall_and_clear() {
        let mut calc = plain();
        handle(
            &mut calc,
            &[
                Digit(2),
                Add,
                Digit(3),
                Equals,
                MemoryStore,
                Clear,
                Digit(4),
                MemoryStore,
                Clear,
                Digit(5),
                MemoryAdd,
            ],
        );
        assert_eq!(calc.memory_slots().len(), 2);
        assert_eq!(calc.memory_slots()[0].to_string(), "9");
        assert_eq!(calc.memory_slots()[1].to_string(), "5");
        assert_eq!(calc.memory().map(|v| v.to_string()), Some("9".to_string()));
        calc.handle(MemorySubtract);
        assert_eq!(calc.memory_slots()[0].to_string(), "4");
        handle(&mut calc, &[Clear, Digit(8), Add, MemoryRecall, Equals]);
        assert_eq!(calc.display(), "12");
        assert_eq!(calc.expression(), "8 + 4 =");
        calc.recall_memory_slot(1);
        assert_eq!(calc.display(), "5");
        calc.handle(MemoryClear);
        assert!(!calc.has_memory());
    }

    #[test]
    fn memory_persists_clear_errors_and_normalizes_negative_zero() {
        let mut calc = plain();
        handle(
            &mut calc,
            &[
                Digit(5),
                ToggleSign,
                MemoryStore,
                Clear,
                Digit(5),
                MemoryAdd,
            ],
        );
        assert_eq!(calc.memory_slots(), &[rust_decimal::Decimal::ZERO]);
        handle(&mut calc, &[Clear, Digit(1), Divide, Digit(0), Equals]);
        assert!(calc.error().is_some());
        assert_eq!(calc.memory_slots().len(), 1);
        calc.handle(MemoryClear);
        assert!(calc.error().is_some());
        assert!(!calc.has_memory());
    }

    #[test]
    fn recall_fills_pending_operand_and_errors_preserve_memory() {
        let mut calc = plain();
        handle(
            &mut calc,
            &[Digit(6), MemoryStore, Clear, Digit(2), Add, MemoryRecall],
        );
        assert_eq!(calc.display(), "6");
        assert_eq!(calc.expression(), "2 + 6");
        calc.handle(Equals);
        assert_eq!(calc.display(), "8");
        handle(&mut calc, &[Digit(1), Divide, Digit(0), Equals]);
        let slots = calc.memory_slots().to_vec();
        calc.recall_memory_slot(0);
        assert!(calc.error().is_some());
        assert_eq!(calc.memory_slots(), slots.as_slice());
    }

    #[test]
    fn memory_overflow_keeps_slot_and_sets_error() {
        let mut calc = plain();
        handle(
            &mut calc,
            &[
                Digit(3),
                Power,
                Digit(6),
                Digit(0),
                Equals,
                MemoryStore,
                MemoryAdd,
            ],
        );
        assert_eq!(calc.display(), "Overflow");
        assert_eq!(calc.error(), Some(super::super::super::CalcError::Overflow));
        assert_eq!(calc.memory_slots().len(), 1);
    }
}
