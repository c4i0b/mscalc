use rust_decimal::Decimal;

use super::{Action, Calculator};

impl Calculator {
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
            .map(|value| self.format_value(*value))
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
        let operand = self.value();
        if let Err(error) = self.memory.add(index, operand) {
            self.set_error(error);
        }
    }

    pub fn memory_subtract_slot(&mut self, index: usize) {
        if self.error.is_some() {
            return;
        }
        let operand = self.value();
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
            Action::MemoryStore => self.memory.store(self.value()),
            Action::MemoryAdd => self.memory_accumulate(false),
            Action::MemorySubtract => self.memory_accumulate(true),
            Action::MemoryRecall => {
                if let Some(value) = self.memory.top() {
                    self.recall_value(value);
                }
            }
            _ => {}
        }
    }

    fn memory_accumulate(&mut self, subtract: bool) {
        let operand = self.value();
        let result = if subtract {
            self.memory.subtract(0, operand)
        } else {
            self.memory.add(0, operand)
        };
        if let Err(error) = result {
            self.set_error(error);
        }
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::Decimal;

    use super::super::super::format::FormatOptions;
    use super::super::Action::*;
    use super::super::{Action, Calculator};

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
    fn memory_recall_formats_rounded_values_and_fills_pending_operand() {
        let mut calculator = plain();
        run(
            &mut calculator,
            &[Digit(1), Divide, Digit(3), Equals, MemoryStore],
        );
        run(
            &mut calculator,
            &[Clear, Digit(3), Add, MemoryRecall, Equals],
        );
        assert_eq!(calculator.display(), "3.333333333333333");
        assert_eq!(calculator.expression(), "3 + 0.3333333333333333 =");

        run(&mut calculator, &[Clear, MemoryRecall]);
        assert_eq!(calculator.display(), "0.3333333333333333");
        run(&mut calculator, &[Multiply, Digit(3), Equals]);
        assert_eq!(calculator.display(), "1");
    }

    #[test]
    fn memory_never_stores_negative_zero() {
        let mut calculator = plain();
        run(&mut calculator, &[Digit(5), ToggleSign, MemoryStore]);
        run(&mut calculator, &[Clear, Digit(5), MemoryAdd]);
        assert_eq!(
            calculator.memory().map(|value| value.to_string()),
            Some("0".to_string())
        );
        run(&mut calculator, &[Clear, MemoryRecall]);
        assert_eq!(calculator.display(), "0");
    }

    #[test]
    fn slots_accumulate_selected_item_and_clear_individually() {
        let mut calculator = plain();
        run(&mut calculator, &[Digit(1), MemoryStore, Clear]);
        run(&mut calculator, &[Digit(2), MemoryStore, Clear]);
        assert_eq!(
            calculator
                .memory_slots()
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>(),
            vec!["2", "1"]
        );
        run(&mut calculator, &[Digit(5), MemoryAdd]);
        assert_eq!(calculator.memory_slots()[0].to_string(), "7");
        assert_eq!(calculator.memory_slots()[1].to_string(), "1");
        calculator.memory_add_slot(1);
        assert_eq!(calculator.memory_slots()[1].to_string(), "6");
        calculator.recall_memory_slot(1);
        assert_eq!(calculator.display(), "6");
        calculator.clear_memory_slot(0);
        assert_eq!(calculator.memory_slots().len(), 1);
        assert_eq!(calculator.memory_slot_text(0), Some("6".to_string()));
        calculator.handle(MemoryClear);
        assert!(!calculator.has_memory());
    }

    #[test]
    fn memory_m_minus_with_empty_store_creates_negative_slot() {
        let mut calculator = plain();
        run(&mut calculator, &[Digit(7), MemorySubtract]);
        assert_eq!(calculator.memory_slots(), &[Decimal::from(-7)]);
        let before = calculator.clone();
        calculator.memory_add_slot(9);
        assert_eq!(calculator.memory_slots(), &[Decimal::from(-7)]);
        assert_eq!(calculator.display(), before.display());
    }
}
