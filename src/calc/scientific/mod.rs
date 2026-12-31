//! Scientific calculator state and evaluation.
//!
//! Display precision stays at 16 significant digits: the shared display widget
//! wraps at two rows in 110px and 28 digits overflow the 360px layout and
//! deterministic captures. Arithmetic keeps rust_decimal's ~28 digits, and
//! callers can request another width through `FormatOptions`/`with_format`.
//!
//! DMS entry is opt-in: decimal entry stays the default. Once DMS is active,
//! a fresh entry treats `.` as the D/M/S separator (`45.30.15` is 45°30'15")
//! and is evaluated as decimal degrees for arithmetic and trig. Toggling DMS
//! on an existing decimal entry keeps decimal-degree semantics and only
//! changes how it is displayed. F-E and DMS are mutually exclusive displays.
mod actions;
mod clipboard;
mod convert;
mod dms;
mod eval;
mod extended;
mod history;
mod input;
mod keys;
mod layout;
mod memory;
mod menu;
mod notation;
mod ops;
mod tokens;
mod unary;

pub use actions::ScientificAction;
pub use dms::{Dms, DmsError};
pub use keys::{
    ScientificChord, ScientificKey, scientific_angle_for_key, scientific_key_for_char,
    scientific_key_for_chord,
};
pub use layout::{
    ANGLE_BUTTON_WIDTH, ANGLE_ROW_HEIGHT, LayoutMetrics, LayoutSpace, MAX_KEY_HEIGHT,
    OPERATOR_ROW_HEIGHT, SECTION_GAP, layout_metrics,
};
pub use menu::{
    BUTTON_GRID, FUNC_ITEMS, GRID_COLUMNS, GRID_ROWS, GridKey, KeyAction, KeyKind, shifted_action,
    trig_items,
};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_audit;
#[cfg(test)]
mod tests_features;
#[cfg(test)]
mod tests_polish;

pub const DISPLAY_SIGNIFICANT_DIGITS: usize = 16;

use rust_decimal::Decimal;

use super::calculator::{Action, CalcError, HistoryStore, MemoryStore};
use super::format::{FormatOptions, format_decimal};
use eval::partial_value;
use notation::format_scientific;
use tokens::{BinaryOp, Token, render_tokens};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AngleUnit {
    Radians,
    #[default]
    Degrees,
    Gradians,
}

impl AngleUnit {
    pub const fn next(self) -> Self {
        match self {
            Self::Degrees => Self::Radians,
            Self::Radians => Self::Gradians,
            Self::Gradians => Self::Degrees,
        }
    }

    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "radians" => Ok(Self::Radians),
            "degrees" => Ok(Self::Degrees),
            "gradians" => Ok(Self::Gradians),
            other => Err(format!(
                "invalid angle unit '{other}': expected radians, degrees or gradians"
            )),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Radians => "radians",
            Self::Degrees => "degrees",
            Self::Gradians => "gradians",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scientific {
    format: FormatOptions,
    angle_unit: AngleUnit,
    entry: String,
    typing: bool,
    tokens: Vec<Token>,
    completed: bool,
    result: Decimal,
    error: Option<CalcError>,
    shift: bool,
    hyp: bool,
    dms: bool,
    dms_entry: bool,
    fe: bool,
    rng: u64,
    memory: MemoryStore,
    history: HistoryStore,
}

impl Default for Scientific {
    fn default() -> Self {
        Self::new()
    }
}

impl Scientific {
    pub fn new() -> Self {
        Self::with_format(FormatOptions::default())
    }

    pub fn with_format(format: FormatOptions) -> Self {
        Self {
            format,
            angle_unit: AngleUnit::default(),
            entry: "0".to_string(),
            typing: true,
            tokens: Vec::new(),
            completed: false,
            result: Decimal::ZERO,
            error: None,
            shift: false,
            hyp: false,
            dms: false,
            dms_entry: false,
            fe: false,
            rng: 0x9E37_79B9_7F4A_7C15,
            memory: MemoryStore::new(),
            history: HistoryStore::default(),
        }
    }

    pub fn with_angle_unit(mut self, angle_unit: AngleUnit) -> Self {
        self.angle_unit = angle_unit;
        self
    }

    pub fn set_angle_unit(&mut self, angle_unit: AngleUnit) {
        if self.error.is_none() {
            self.angle_unit = angle_unit;
        }
    }

    pub fn cycle_angle_unit(&mut self) -> AngleUnit {
        if self.error.is_none() {
            self.angle_unit = self.angle_unit.next();
        }
        self.angle_unit
    }

    pub fn angle_unit(&self) -> AngleUnit {
        self.angle_unit
    }

    pub fn shift_active(&self) -> bool {
        self.shift
    }

    pub fn hyp_active(&self) -> bool {
        self.hyp
    }

    pub fn toggle_hyp(&mut self) {
        if self.error.is_none() {
            self.hyp = !self.hyp;
        }
    }

    pub fn dms_active(&self) -> bool {
        self.dms
    }

    pub fn fe_active(&self) -> bool {
        self.fe
    }

    pub fn toggle_fe(&mut self) {
        if self.error.is_none() {
            self.fe = !self.fe;
            if self.fe {
                self.leave_dms();
            }
        }
    }

    pub fn toggle_dms(&mut self) {
        if self.error.is_some() {
            return;
        }
        if self.dms {
            self.leave_dms();
        } else {
            self.dms = true;
            self.dms_entry = false;
            self.fe = false;
        }
    }

    fn leave_dms(&mut self) {
        if self.dms
            && self.dms_entry
            && self.typing
            && let Ok(value) = self.try_parse_entry()
        {
            self.entry = value.normalize().to_string();
        }
        self.dms = false;
        self.dms_entry = false;
    }

    pub fn dms_entry_active(&self) -> bool {
        self.dms_entry
    }

    pub fn handle_key(&mut self, key: ScientificKey) {
        match key {
            ScientificKey::Base(action) => self.handle(action),
            ScientificKey::Extra(action) => self.handle_extra(action),
        }
    }

    pub fn handle_extra(&mut self, action: ScientificAction) {
        if self.error.is_some() {
            return;
        }
        match action {
            ScientificAction::Cube
            | ScientificAction::Cbrt
            | ScientificAction::TwoPow
            | ScientificAction::Sinh
            | ScientificAction::Cosh
            | ScientificAction::Tanh
            | ScientificAction::Asin
            | ScientificAction::Acos
            | ScientificAction::Atan
            | ScientificAction::Asinh
            | ScientificAction::Acosh
            | ScientificAction::Atanh
            | ScientificAction::Floor
            | ScientificAction::Ceil
            | ScientificAction::Sec
            | ScientificAction::Csc
            | ScientificAction::Cot
            | ScientificAction::Asec
            | ScientificAction::Acsc
            | ScientificAction::Acot
            | ScientificAction::Sech
            | ScientificAction::Csch
            | ScientificAction::Coth
            | ScientificAction::Asech
            | ScientificAction::Acsch
            | ScientificAction::Acoth
            | ScientificAction::DmsConvert
            | ScientificAction::Degrees => self.unary_extension(action),
            ScientificAction::YRoot | ScientificAction::LogBase => {
                self.apply_extra_operator(action)
            }
            ScientificAction::Rand => self.insert_random(),
            ScientificAction::Dms => self.toggle_dms(),
            ScientificAction::Fe => self.toggle_fe(),
        }
        if !matches!(action, ScientificAction::Dms | ScientificAction::Fe) {
            self.shift = false;
        }
    }

    pub fn handle(&mut self, action: Action) {
        if self.error.is_some() {
            match action {
                Action::Digit(digit) => {
                    self.reset();
                    self.input_digit(digit);
                }
                Action::Decimal => {
                    self.reset();
                    self.entry = "0.".to_string();
                }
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
            Action::ToggleSign => self.toggle_sign(),
            Action::Add => self.apply_operator(BinaryOp::Add),
            Action::Subtract => self.apply_operator(BinaryOp::Subtract),
            Action::Multiply => self.apply_operator(BinaryOp::Multiply),
            Action::Divide => self.apply_operator(BinaryOp::Divide),
            Action::Power => self.apply_operator(BinaryOp::Power),
            Action::Modulo => self.apply_operator(BinaryOp::Modulo),
            Action::Equals => self.equals(),
            Action::Percent
            | Action::SquareRoot
            | Action::Square
            | Action::Reciprocal
            | Action::Abs
            | Action::TenPow
            | Action::Sin
            | Action::Cos
            | Action::Tan
            | Action::Log
            | Action::Ln
            | Action::Exp
            | Action::Factorial => self.unary(action),
            Action::Pi => self.insert_constant(Decimal::PI),
            Action::Euler => self.insert_constant(Decimal::E),
            Action::OpenParen => self.open_paren(),
            Action::CloseParen => self.close_paren(),
            Action::Shift => self.shift = !self.shift,
            Action::ClearHistory => self.clear_history(),
            Action::MemoryClear
            | Action::MemoryRecall
            | Action::MemoryAdd
            | Action::MemorySubtract
            | Action::MemoryStore => self.memory_action(action),
        }
        if action != Action::Shift {
            self.shift = false;
        }
    }

    pub fn display(&self) -> String {
        match self.error {
            Some(error) => error.message().to_string(),
            None if self.dms => self.dms_display(),
            None if self.fe => format_scientific(self.current_value(), self.format),
            None if self.typing => self.localized_entry(),
            None if self.completed => format_decimal(self.result, self.format),
            None => match partial_value(&self.tokens) {
                Ok(value) => format_decimal(value, self.format),
                Err(_) => format_decimal(Decimal::ZERO, self.format),
            },
        }
    }

    fn dms_display(&self) -> String {
        if self.dms_entry && self.typing {
            return match Dms::parse_entry(&self.entry) {
                Ok(dms) => dms.format(self.format),
                Err(_) => self.entry.clone(),
            };
        }
        Dms::from_decimal(self.current_value()).format(self.format)
    }

    fn localized_entry(&self) -> String {
        let internal = self.entry.clone();
        let separator = self.format.decimal_separator;
        if separator == '.' {
            internal
        } else {
            internal.replace('.', &separator.to_string())
        }
    }

    fn entry_display(&self) -> String {
        if self.dms && self.dms_entry && self.typing {
            self.dms_display()
        } else {
            self.localized_entry()
        }
    }

    pub fn expression(&self) -> String {
        if self.tokens.is_empty() {
            return String::new();
        }
        let base = render_tokens(&self.tokens);
        if self.completed {
            format!("{base} =")
        } else if self.typing && self.entry != "0" {
            format!("{base} {}", self.entry_display())
        } else {
            base
        }
    }

    pub fn error(&self) -> Option<CalcError> {
        self.error
    }

    pub fn is_error(&self) -> bool {
        self.error.is_some()
    }

    pub fn entry_has_input(&self) -> bool {
        self.typing && self.entry != "0"
    }

    fn reset(&mut self) {
        let format = self.format;
        let angle_unit = self.angle_unit;
        let rng = self.rng;
        let memory = std::mem::take(&mut self.memory);
        let history = std::mem::take(&mut self.history);
        *self = Self::with_format(format);
        self.angle_unit = angle_unit;
        self.rng = rng;
        self.memory = memory;
        self.history = history;
    }

    fn insert_random(&mut self) {
        self.rng = self
            .rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let digits = (self.rng >> 33) % 999_999_999 + 1;
        let value = Decimal::new(digits as i64, 9);
        self.insert_constant(value);
    }

    fn start_new_expression(&mut self) {
        self.tokens.clear();
        self.completed = false;
        self.result = Decimal::ZERO;
        self.entry = "0".to_string();
        self.typing = true;
        self.dms_entry = false;
    }

    fn end_entry(&mut self) {
        self.typing = false;
        self.entry = "0".to_string();
        self.dms_entry = false;
    }

    fn set_error(&mut self, error: CalcError) {
        self.reset();
        self.error = Some(error);
    }
}
