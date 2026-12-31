use super::super::calculator::MAX_MEMORY_SLOTS;
use super::{Programmer, ProgrammerAction, resize};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct MemorySlots {
    slots: Vec<u64>,
}

impl MemorySlots {
    pub(super) fn slots(&self) -> &[u64] {
        &self.slots
    }

    pub(super) fn top(&self) -> Option<u64> {
        self.slots.first().copied()
    }

    pub(super) fn has_memory(&self) -> bool {
        !self.slots.is_empty()
    }

    pub(super) fn recall(&self, index: usize) -> Option<u64> {
        self.slots.get(index).copied()
    }

    pub(super) fn store(&mut self, value: u64, mask: u64) {
        self.slots.insert(0, value & mask);
        self.slots.truncate(MAX_MEMORY_SLOTS);
    }

    pub(super) fn add(&mut self, index: usize, operand: u64, mask: u64) {
        let operand = operand & mask;
        if self.slots.is_empty() {
            self.store(operand, mask);
            return;
        }
        if let Some(slot) = self.slots.get_mut(index) {
            *slot = slot.wrapping_add(operand) & mask;
        }
    }

    pub(super) fn subtract(&mut self, index: usize, operand: u64, mask: u64) {
        let operand = operand & mask;
        if self.slots.is_empty() {
            self.store(0u64.wrapping_sub(operand), mask);
            return;
        }
        if let Some(slot) = self.slots.get_mut(index) {
            *slot = slot.wrapping_sub(operand) & mask;
        }
    }

    pub(super) fn clear_slot(&mut self, index: usize) {
        if index < self.slots.len() {
            self.slots.remove(index);
        }
    }

    pub(super) fn clear_all(&mut self) {
        self.slots.clear();
    }

    pub(super) fn resize(&mut self, from: super::BitWidth, to: super::BitWidth) {
        for slot in &mut self.slots {
            *slot = resize(*slot, from, to);
        }
    }
}

impl Programmer {
    pub fn memory_slots(&self) -> &[u64] {
        self.memory.slots()
    }

    pub fn memory_slot_text(&self, index: usize) -> Option<String> {
        self.memory
            .recall(index)
            .map(|value| super::format_value(value, self.base, self.width, self.format))
    }

    pub fn recall_memory_slot(&mut self, index: usize) {
        if self.error.is_some() {
            return;
        }
        if let Some(value) = self.memory.recall(index) {
            self.recall_memory(value);
        }
    }

    pub fn memory_add_slot(&mut self, index: usize) {
        if self.error.is_some() {
            return;
        }
        let operand = self.current_value();
        let mask = self.width.mask();
        self.memory.add(index, operand, mask);
    }

    pub fn memory_subtract_slot(&mut self, index: usize) {
        if self.error.is_some() {
            return;
        }
        let operand = self.current_value();
        let mask = self.width.mask();
        self.memory.subtract(index, operand, mask);
    }

    pub fn clear_memory_slot(&mut self, index: usize) {
        self.memory.clear_slot(index);
    }

    fn recall_memory(&mut self, value: u64) {
        let value = value & self.width.mask();
        self.prepare_entry();
        self.entry = value;
    }

    pub(super) fn memory_action(&mut self, action: ProgrammerAction) {
        let mask = self.width.mask();
        let operand = self.current_value();
        match action {
            ProgrammerAction::MemoryClear => self.memory.clear_all(),
            ProgrammerAction::MemoryStore => self.memory.store(operand, mask),
            ProgrammerAction::MemoryRecall => {
                if let Some(value) = self.memory.top() {
                    self.recall_memory(value);
                }
            }
            ProgrammerAction::MemoryAdd => self.memory.add(0, operand, mask),
            ProgrammerAction::MemorySubtract => self.memory.subtract(0, operand, mask),
            _ => {}
        }
    }
}
