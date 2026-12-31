use std::str::FromStr;

use rust_decimal::Decimal;

use super::{UnitCategory, UnitConverter, UnitError};

pub const MAX_INPUT_DIGITS: usize = 16;
pub const DISPLAY_SIGNIFICANT_DIGITS: usize = 12;
const SIDE_MARKER: char = '\u{1f}';

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitSide {
    From,
    To,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnitInputError {
    InvalidInput,
    Conversion(UnitError),
}

impl From<UnitError> for UnitInputError {
    fn from(error: UnitError) -> Self {
        Self::Conversion(error)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitInput {
    active: UnitSide,
    text: String,
}

impl Default for UnitInput {
    fn default() -> Self {
        Self {
            active: UnitSide::From,
            text: "1".to_string(),
        }
    }
}

impl UnitInput {
    pub fn from_encoded(raw: &str) -> Self {
        if let Some(rest) = raw.strip_prefix(SIDE_MARKER) {
            let mut chars = rest.chars();
            let marker = chars.next();
            let text = chars.as_str().to_string();
            match marker {
                Some('T') => Self {
                    active: UnitSide::To,
                    text,
                },
                Some('F') => Self {
                    active: UnitSide::From,
                    text,
                },
                _ => Self {
                    active: UnitSide::From,
                    text: raw.to_string(),
                },
            }
        } else {
            Self {
                active: UnitSide::From,
                text: raw.to_string(),
            }
        }
    }

    pub fn to_encoded(&self) -> String {
        match self.active {
            UnitSide::From if !self.text.starts_with(SIDE_MARKER) => self.text.clone(),
            UnitSide::From => format!("{SIDE_MARKER}F{}", self.text),
            UnitSide::To => format!("{SIDE_MARKER}T{}", self.text),
        }
    }

    pub fn active(&self) -> UnitSide {
        self.active
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn active_decimal(&self) -> Result<Decimal, UnitInputError> {
        parse_text(&self.text)
    }

    pub fn complement_decimal(&self, converter: &UnitConverter) -> Result<Decimal, UnitInputError> {
        let value = self.active_decimal()?;
        match self.active {
            UnitSide::From => converter.convert(value).map_err(UnitInputError::from),
            UnitSide::To => {
                let reverse = UnitConverter::with_units(converter.to_unit(), converter.from_unit())
                    .map_err(UnitInputError::from)?;
                reverse.convert(value).map_err(UnitInputError::from)
            }
        }
    }

    pub fn activate(
        &mut self,
        side: UnitSide,
        converter: &UnitConverter,
    ) -> Result<Decimal, UnitInputError> {
        if side == self.active {
            return self.complement_decimal(converter);
        }
        let value = self.complement_decimal(converter)?;
        self.active = side;
        self.text = format_input_value(value);
        Ok(value)
    }

    pub fn set_from_text(
        &mut self,
        converter: &UnitConverter,
        text: impl Into<String>,
    ) -> Result<Decimal, UnitInputError> {
        self.active = UnitSide::From;
        self.text = text.into();
        self.sanitize_for(converter.category());
        self.complement_decimal(converter)
    }

    pub fn set_to_text(
        &mut self,
        converter: &UnitConverter,
        text: impl Into<String>,
    ) -> Result<Decimal, UnitInputError> {
        self.active = UnitSide::To;
        self.text = text.into();
        self.sanitize_for(converter.category());
        self.complement_decimal(converter)
    }

    pub fn sanitize_for(&mut self, category: UnitCategory) {
        if !category.supports_negative() {
            self.strip_sign();
        }
    }

    pub fn toggle_sign_for(&mut self, category: UnitCategory) {
        self.toggle_sign_if(category.supports_negative());
    }

    pub fn toggle_sign_if(&mut self, allowed: bool) {
        if allowed {
            self.toggle_sign();
        } else {
            self.strip_sign();
        }
    }

    pub fn paste_text(
        &mut self,
        converter: &UnitConverter,
        raw: &str,
    ) -> Result<Decimal, UnitInputError> {
        self.text = sanitize_pasted_text(raw, converter.category().supports_negative());
        self.complement_decimal(converter)
    }

    fn strip_sign(&mut self) {
        if let Some(rest) = self.text.strip_prefix('-') {
            self.text = if rest.is_empty() || rest == "." {
                format!("0{rest}")
            } else {
                rest.to_string()
            };
        }
    }

    pub fn press_digit(&mut self, digit: u8) {
        if digit > 9 {
            return;
        }
        if !is_numeric_literal(&self.text) || self.text == "0" || self.text == "-0" {
            let sign = if self.text.starts_with('-') { "-" } else { "" };
            self.text = format!("{sign}{digit}");
            return;
        }
        if digit_count(&self.text) >= MAX_INPUT_DIGITS {
            return;
        }
        self.text.push(char::from(b'0' + digit));
    }

    pub fn press_decimal(&mut self) {
        if !is_numeric_literal(&self.text) {
            self.text = if self.text.starts_with('-') {
                "-0.".to_string()
            } else {
                "0.".to_string()
            };
            return;
        }
        if !self.text.contains('.') {
            self.text.push('.');
        }
    }

    pub fn backspace(&mut self) {
        self.text.pop();
        if self.text.is_empty() || self.text == "-" {
            self.text = "0".to_string();
        }
    }

    pub fn clear_entry(&mut self) {
        self.text = "0".to_string();
    }

    pub fn toggle_sign(&mut self) {
        if !is_numeric_literal(&self.text) {
            return;
        }
        if let Some(rest) = self.text.strip_prefix('-') {
            self.text = rest.to_string();
        } else if self.text.chars().any(|ch| ch.is_ascii_digit() && ch != '0') {
            self.text.insert(0, '-');
        }
    }

    pub fn swap(&mut self, converter: &mut UnitConverter) {
        let other = self.complement_decimal(converter);
        converter.swap();
        if let Ok(value) = other {
            self.text = format_input_value(value);
        }
    }
}

pub fn parse_text(text: &str) -> Result<Decimal, UnitInputError> {
    let trimmed = text.trim();
    let normalized = normalize_decimal_text(trimmed);
    let without_trailing = normalized
        .strip_suffix('.')
        .filter(|rest| !rest.is_empty())
        .unwrap_or(&normalized);
    Decimal::from_str(without_trailing).map_err(|_| UnitInputError::InvalidInput)
}

fn normalize_decimal_text(text: &str) -> String {
    let last_separator = text.rfind(['.', ',']);
    let mut normalized = String::with_capacity(text.len());
    for (index, ch) in text.char_indices() {
        if matches!(ch, '.' | ',') {
            if Some(index) == last_separator {
                normalized.push('.');
            }
        } else if !ch.is_whitespace() {
            normalized.push(ch);
        }
    }
    normalized
}

pub fn format_input_value(value: Decimal) -> String {
    let options = crate::calc::format::FormatOptions {
        grouping: false,
        max_significant_digits: DISPLAY_SIGNIFICANT_DIGITS,
        ..crate::calc::format::FormatOptions::default()
    };
    crate::calc::format::format_decimal(value, options)
}

pub fn format_display_value(value: Decimal) -> String {
    format_display_value_with(value, crate::calc::format::FormatOptions::default())
}

pub fn format_display_value_with(
    value: Decimal,
    options: crate::calc::format::FormatOptions,
) -> String {
    let options = crate::calc::format::FormatOptions {
        max_significant_digits: DISPLAY_SIGNIFICANT_DIGITS,
        ..options
    };
    crate::calc::format::format_decimal(value, options)
}

pub fn localize_input_text(text: &str, options: crate::calc::format::FormatOptions) -> String {
    if options.decimal_separator == '.' {
        return text.to_owned();
    }
    let separator = options.decimal_separator.to_string();
    text.replace('.', &separator)
}

pub fn sanitize_pasted_text(raw: &str, allow_negative: bool) -> String {
    let trimmed = raw.trim();
    let negative = allow_negative && trimmed.starts_with('-');
    let last_separator = trimmed.rfind(['.', ',']);
    let mut out = String::new();
    for (index, ch) in trimmed.char_indices() {
        if ch.is_whitespace() {
            continue;
        }
        if ch.is_ascii_digit() {
            out.push(ch);
        } else if matches!(ch, '.' | ',') && Some(index) == last_separator {
            if out.is_empty() {
                out.push('0');
            }
            out.push('.');
        }
    }
    if out.is_empty() {
        out.push('0');
    }
    if negative && out.chars().any(|ch| ch.is_ascii_digit() && ch != '0') {
        out.insert(0, '-');
    }
    out
}

pub fn is_numeric_literal(text: &str) -> bool {
    let unsigned = text.strip_prefix('-').unwrap_or(text);
    !unsigned.is_empty()
        && unsigned != "."
        && unsigned.matches('.').count() <= 1
        && unsigned.chars().all(|ch| ch.is_ascii_digit() || ch == '.')
}

fn digit_count(text: &str) -> usize {
    text.chars().filter(char::is_ascii_digit).count()
}

#[cfg(test)]
#[path = "input_tests.rs"]
mod tests;
