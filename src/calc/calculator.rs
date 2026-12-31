mod binary;
mod clipboard;
mod entry;
mod history;
mod memory;
mod memory_store;
mod unary;

use super::format::{FormatOptions, format_decimal};
pub use history::{HistoryEntry, HistoryStore};
pub use memory_store::{MAX_MEMORY_SLOTS, MemoryStore};
use rust_decimal::Decimal;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Digit(u8),
    Decimal,
    Backspace,
    Clear,
    ClearEntry,
    ClearHistory,
    ToggleSign,
    Add,
    Subtract,
    Multiply,
    Divide,
    Equals,
    Percent,
    SquareRoot,
    Square,
    Reciprocal,
    Abs,
    TenPow,
    Shift,
    MemoryClear,
    MemoryRecall,
    MemoryAdd,
    MemorySubtract,
    MemoryStore,
    Sin,
    Cos,
    Tan,
    Log,
    Ln,
    Exp,
    Power,
    Modulo,
    Factorial,
    Pi,
    Euler,
    OpenParen,
    CloseParen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalcError {
    DivideByZero,
    InvalidInput,
    Overflow,
    UndefinedResult,
}

impl CalcError {
    pub fn message(self) -> &'static str {
        [
            "Cannot divide by zero",
            "Invalid input",
            "Overflow",
            "Result is undefined",
        ][self as usize]
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Calculator {
    format: FormatOptions,
    entry: String,
    typing: bool,
    current: Decimal,
    pending: Option<(binary::BinaryOp, Decimal)>,
    awaiting_operand: bool,
    last: Option<(binary::BinaryOp, Decimal)>,
    expression: String,
    error: Option<CalcError>,
    memory: MemoryStore,
    history: HistoryStore,
}

impl Default for Calculator {
    fn default() -> Self {
        Self::new()
    }
}

impl Calculator {
    pub fn new() -> Self {
        Self::with_format(FormatOptions::default())
    }

    pub fn with_format(format: FormatOptions) -> Self {
        Self {
            format,
            entry: "0".to_string(),
            typing: true,
            current: Decimal::ZERO,
            pending: None,
            awaiting_operand: false,
            last: None,
            expression: String::new(),
            error: None,
            memory: MemoryStore::new(),
            history: HistoryStore::default(),
        }
    }

    pub fn handle(&mut self, action: Action) {
        if self.error.is_some() {
            match action {
                Action::Clear | Action::ClearEntry => self.reset(),
                Action::ClearHistory => self.clear_history(),
                Action::MemoryClear => self.memory.clear_all(),
                _ => {}
            }
            return;
        }
        match action {
            Action::Digit(digit) => self.input_digit(digit),
            Action::Decimal => self.input_decimal(),
            Action::Backspace => self.backspace(),
            Action::Clear => self.reset(),
            Action::ClearEntry => self.clear_entry(),
            Action::ClearHistory => self.clear_history(),
            Action::ToggleSign => self.toggle_sign(),
            Action::Add => self.apply_operator(binary::BinaryOp::Add),
            Action::Subtract => self.apply_operator(binary::BinaryOp::Subtract),
            Action::Multiply => self.apply_operator(binary::BinaryOp::Multiply),
            Action::Divide => self.apply_operator(binary::BinaryOp::Divide),
            Action::Equals => self.equals(),
            Action::Percent => self.percent(),
            Action::SquareRoot | Action::Square | Action::Reciprocal => self.unary(action),
            Action::MemoryClear
            | Action::MemoryRecall
            | Action::MemoryAdd
            | Action::MemorySubtract
            | Action::MemoryStore => self.memory_action(action),
            Action::Sin
            | Action::Cos
            | Action::Tan
            | Action::Log
            | Action::Ln
            | Action::Exp
            | Action::Power
            | Action::Modulo
            | Action::Factorial
            | Action::Abs
            | Action::TenPow
            | Action::Shift
            | Action::Pi
            | Action::Euler
            | Action::OpenParen
            | Action::CloseParen => {}
        }
    }

    pub fn display(&self) -> String {
        match self.error {
            Some(error) => error.message().to_string(),
            None if self.typing => entry::format_entry(&self.entry, self.format),
            None => self.format_value(self.current),
        }
    }

    pub fn expression(&self) -> String {
        self.expression.clone()
    }

    pub fn error(&self) -> Option<CalcError> {
        self.error
    }

    fn reset(&mut self) {
        let format = self.format;
        let memory = std::mem::take(&mut self.memory);
        let history = std::mem::take(&mut self.history);
        *self = Self::with_format(format);
        self.memory = memory;
        self.history = history;
    }

    pub(super) fn begin_entry(&mut self) {
        self.reset_entry();
        if self.pending.is_some() {
            self.awaiting_operand = false;
        }
    }

    pub(super) fn reset_entry(&mut self) {
        self.entry = "0".to_string();
        self.typing = true;
        self.current = Decimal::ZERO;
        self.last = None;
        if self.pending.is_none() {
            self.expression.clear();
        }
    }

    fn value(&self) -> Decimal {
        if self.typing {
            Self::parse_entry(&self.entry)
        } else {
            self.current
        }
    }

    fn format_value(&self, value: Decimal) -> String {
        format_decimal(value, self.format)
    }
}
