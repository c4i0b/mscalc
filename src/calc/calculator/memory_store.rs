use rust_decimal::Decimal;

use super::CalcError;

pub const MAX_MEMORY_SLOTS: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MemoryStore {
    slots: Vec<Decimal>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn slots(&self) -> &[Decimal] {
        &self.slots
    }

    pub fn top(&self) -> Option<Decimal> {
        self.slots.first().copied()
    }

    pub fn has_memory(&self) -> bool {
        !self.slots.is_empty()
    }

    pub fn recall(&self, index: usize) -> Option<Decimal> {
        self.slots.get(index).copied()
    }

    pub fn store(&mut self, value: Decimal) {
        self.slots.insert(0, normalize_memory(value));
        self.slots.truncate(MAX_MEMORY_SLOTS);
    }

    pub fn add(&mut self, index: usize, operand: Decimal) -> Result<(), CalcError> {
        if self.slots.is_empty() {
            self.store(operand);
            return Ok(());
        }
        let Some(slot) = self.slots.get(index).copied() else {
            return Ok(());
        };
        let value = slot.checked_add(operand).ok_or(CalcError::Overflow)?;
        if let Some(destination) = self.slots.get_mut(index) {
            *destination = normalize_memory(value);
        }
        Ok(())
    }

    pub fn subtract(&mut self, index: usize, operand: Decimal) -> Result<(), CalcError> {
        if self.slots.is_empty() {
            self.store(-operand);
            return Ok(());
        }
        let Some(slot) = self.slots.get(index).copied() else {
            return Ok(());
        };
        let value = slot.checked_sub(operand).ok_or(CalcError::Overflow)?;
        if let Some(destination) = self.slots.get_mut(index) {
            *destination = normalize_memory(value);
        }
        Ok(())
    }

    pub fn clear_slot(&mut self, index: usize) {
        if index < self.slots.len() {
            self.slots.remove(index);
        }
    }

    pub fn clear_all(&mut self) {
        self.slots.clear();
    }
}

pub(super) fn normalize_memory(value: Decimal) -> Decimal {
    if value.is_zero() {
        Decimal::ZERO
    } else {
        value.normalize()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_newest_first_and_caps_at_hundred() {
        let mut memory = MemoryStore::new();
        assert!(!memory.has_memory());
        assert_eq!(memory.top(), None);
        for value in 1..=105 {
            memory.store(Decimal::from(value));
        }
        assert_eq!(memory.slots().len(), MAX_MEMORY_SLOTS);
        assert_eq!(memory.slots()[0], Decimal::from(105));
        assert_eq!(memory.slots()[99], Decimal::from(6));
        assert_eq!(memory.top(), Some(Decimal::from(105)));
    }

    #[test]
    fn updates_selected_slot_and_handles_empty_accumulation() {
        let mut memory = MemoryStore::new();
        memory.add(0, Decimal::from(7)).unwrap();
        assert_eq!(memory.slots(), &[Decimal::from(7)]);
        memory.store(Decimal::from(20));
        memory.store(Decimal::from(10));
        memory.add(1, Decimal::from(5)).unwrap();
        assert_eq!(
            memory.slots(),
            &[Decimal::from(10), Decimal::from(25), Decimal::from(7)]
        );
        memory.subtract(0, Decimal::from(4)).unwrap();
        assert_eq!(
            memory.slots(),
            &[Decimal::from(6), Decimal::from(25), Decimal::from(7)]
        );
        memory.clear_slot(1);
        assert_eq!(memory.slots(), &[Decimal::from(6), Decimal::from(7)]);
        memory.clear_all();
        assert!(!memory.has_memory());

        let mut negative = MemoryStore::new();
        negative.subtract(0, Decimal::from(9)).unwrap();
        assert_eq!(negative.slots(), &[Decimal::from(-9)]);
    }

    #[test]
    fn preserves_slots_on_overflow_and_normalizes_negative_zero() {
        let mut memory = MemoryStore::new();
        memory.store(Decimal::MAX);
        assert_eq!(memory.add(0, Decimal::ONE), Err(CalcError::Overflow));
        assert_eq!(memory.slots(), &[Decimal::MAX]);
        let mut zeroed = MemoryStore::new();
        zeroed.store(Decimal::from(5));
        zeroed.subtract(0, Decimal::from(5)).unwrap();
        assert_eq!(zeroed.slots(), &[Decimal::ZERO]);
        zeroed.add(0, -Decimal::ZERO).unwrap();
        assert!(!zeroed.slots()[0].is_sign_negative());
    }
}
