pub(crate) mod layout;
mod memory;
#[cfg(test)]
mod memory_tests;
mod ops;
mod parser;
mod paste;
#[cfg(test)]
mod paste_tests;
mod state;

use crate::calc::calculator::CalcError;
use crate::calc::format::FormatOptions;

pub use crate::calc::calculator::MAX_MEMORY_SLOTS;
pub use ops::{Base, BitWidth, ShiftMode};
use ops::{format_raw_value, format_value, sign_extend, to_raw};
use parser::render_tokens;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgrammerAction {
    Digit(u8),
    SetBase(Base),
    SetWidth(BitWidth),
    SetShiftMode(ShiftMode),
    Clear,
    ClearEntry,
    Backspace,
    ToggleSign,
    ToggleBit(u8),
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    BitAnd,
    BitOr,
    BitXor,
    BitNand,
    BitNor,
    BitNot,
    ShiftLeft,
    ShiftRight,
    RotateLeft,
    RotateRight,
    RotateLeftByOne,
    RotateRightByOne,
    RotateLeftThroughCarryByOne,
    RotateRightThroughCarryByOne,
    MemoryClear,
    MemoryRecall,
    MemoryStore,
    MemoryAdd,
    MemorySubtract,
    Equals,
    OpenParen,
    CloseParen,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Programmer {
    format: FormatOptions,
    base: Base,
    width: BitWidth,
    shift_mode: ShiftMode,
    memory: memory::MemorySlots,
    entry: u64,
    typing: bool,
    tokens: Vec<parser::Token>,
    completed: bool,
    result: u64,
    last_op: Option<(ops::BinaryOp, u64)>,
    carry: bool,
    error: Option<CalcError>,
}

impl Default for Programmer {
    fn default() -> Self {
        Self::new()
    }
}

pub(super) fn resize(value: u64, from: BitWidth, to: BitWidth) -> u64 {
    to_raw(sign_extend(value, from), to)
}

impl Programmer {
    pub fn new() -> Self {
        Self::with_format(FormatOptions::default())
    }

    pub fn with_format(format: FormatOptions) -> Self {
        Self {
            format,
            base: Base::Dec,
            width: BitWidth::Qword,
            shift_mode: ShiftMode::Arithmetic,
            memory: memory::MemorySlots::default(),
            entry: 0,
            typing: true,
            tokens: Vec::new(),
            completed: false,
            result: 0,
            last_op: None,
            carry: false,
            error: None,
        }
    }

    pub fn display(&self) -> String {
        if let Some(error) = self.error {
            return error.message().to_string();
        }
        format_value(self.current_value(), self.base, self.width, self.format)
    }

    pub fn display_rows(&self) -> [(Base, String); 4] {
        if self.error.is_some() {
            return [Base::Hex, Base::Dec, Base::Oct, Base::Bin].map(|base| (base, String::new()));
        }
        let value = self.current_value();
        [Base::Hex, Base::Dec, Base::Oct, Base::Bin]
            .map(|base| (base, format_value(value, base, self.width, self.format)))
    }

    pub fn copy_text(&self) -> String {
        if let Some(error) = self.error {
            return error.message().to_string();
        }
        format_raw_value(self.current_value(), self.base, self.width)
    }

    pub(super) fn current_value(&self) -> u64 {
        if self.typing {
            return self.entry;
        }
        if self.completed {
            return self.result;
        }
        parser::partial_value(&self.tokens, self.width).unwrap_or(0)
    }

    pub fn value_bits(&self) -> u64 {
        if self.error.is_some() {
            return 0;
        }
        self.current_value() & self.width.mask()
    }

    pub fn expression(&self) -> String {
        if self.tokens.is_empty() {
            return String::new();
        }
        let base = render_tokens(&self.tokens, self.base, self.width, self.format);
        if self.completed {
            format!("{base} =")
        } else if self.typing && self.entry != 0 {
            format!(
                "{base} {}",
                format_value(self.entry, self.base, self.width, self.format)
            )
        } else {
            base
        }
    }

    pub fn error(&self) -> Option<CalcError> {
        self.error
    }

    pub fn base(&self) -> Base {
        self.base
    }

    pub fn width(&self) -> BitWidth {
        self.width
    }

    pub fn shift_mode(&self) -> ShiftMode {
        self.shift_mode
    }

    pub fn carry(&self) -> bool {
        self.carry
    }

    pub fn memory(&self) -> Option<u64> {
        self.memory.top().map(|value| value & self.width.mask())
    }

    pub fn has_memory(&self) -> bool {
        self.memory.has_memory()
    }

    pub fn clear_action(&self) -> ProgrammerAction {
        if self.typing && (self.entry != 0 || !self.tokens.is_empty()) {
            ProgrammerAction::ClearEntry
        } else {
            ProgrammerAction::Clear
        }
    }

    pub fn clear_label(&self) -> &'static str {
        if self.clear_action() == ProgrammerAction::ClearEntry {
            "CE"
        } else {
            "C"
        }
    }

    pub(super) fn reset(&mut self) {
        let format = self.format;
        let base = self.base;
        let width = self.width;
        let shift_mode = self.shift_mode;
        let memory = self.memory.clone();
        *self = Self::with_format(format);
        self.base = base;
        self.width = width;
        self.shift_mode = shift_mode;
        self.memory = memory;
    }
}

#[cfg(test)]
mod behavior_tests;
#[cfg(test)]
mod depth_tests;
#[cfg(test)]
mod tests;
