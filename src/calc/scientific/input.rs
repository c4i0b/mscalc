use rust_decimal::Decimal;

use super::super::calculator::CalcError;
use super::super::format::format_decimal;
use super::Scientific;
use super::dms::Dms;
use super::tokens::Token;

impl Scientific {
    pub(super) fn try_parse_entry(&self) -> Result<Decimal, CalcError> {
        if self.dms && self.dms_entry {
            return Dms::parse_entry(&self.entry)
                .map(|dms| dms.to_decimal_degrees())
                .map_err(|_| CalcError::InvalidInput);
        }
        let text = self.entry.trim_end_matches('.');
        text.parse().map_err(|_| CalcError::InvalidInput)
    }

    pub(super) fn parse_entry(&self) -> Decimal {
        self.try_parse_entry().unwrap_or(Decimal::ZERO)
    }

    pub(super) fn push_formatted(&mut self, value: Decimal) {
        let text = format_decimal(value, self.format);
        self.tokens.push(Token::Value(value, text));
    }

    pub(super) fn reset_if_after_atom(&mut self) {
        let typed = self.typing && self.entry != "0";
        let after = matches!(self.tokens.last(), Some(Token::Value(..) | Token::RParen));
        if self.completed || typed || (!self.typing && after) {
            self.start_new_expression();
        }
    }

    fn prepare_entry(&mut self) {
        if self.completed {
            self.start_new_expression();
        } else if !self.typing {
            if !matches!(self.tokens.last(), Some(Token::Op(_) | Token::LParen)) {
                self.tokens.clear();
            }
            self.entry = "0".to_string();
            self.typing = true;
        }
    }

    fn begin_fresh_dms_entry(&mut self) {
        if self.dms && !self.dms_entry && self.typing && self.entry == "0" {
            self.dms_entry = true;
        }
    }

    pub(super) fn input_digit(&mut self, digit: u8) {
        if digit > 9 {
            return;
        }
        self.prepare_entry();
        self.begin_fresh_dms_entry();
        if self.entry == "0" {
            self.entry = digit.to_string();
            return;
        }
        if self.dms_entry {
            let separators = self.entry.matches('.').count();
            let last = self.entry.rsplit('.').next().unwrap_or("");
            if separators > 0 && last.len() >= 2 {
                return;
            }
        }
        let candidate = format!("{}{}", self.entry, digit);
        let digits: String = candidate.chars().filter(|c| c.is_ascii_digit()).collect();
        if digits.trim_start_matches('0').len() <= 16 {
            self.entry = candidate;
        }
    }

    pub(super) fn input_decimal(&mut self) {
        self.prepare_entry();
        self.begin_fresh_dms_entry();
        if self.dms_entry {
            if self.entry.ends_with('.') {
                return;
            }
            if self.entry.matches('.').count() < 2 {
                self.entry.push('.');
            }
        } else if !self.entry.contains('.') {
            self.entry.push('.');
        }
    }

    pub(super) fn backspace(&mut self) {
        let awaiting = matches!(self.tokens.last(), Some(Token::Op(_) | Token::LParen));
        if self.completed || (!self.typing && !awaiting) {
            return self.reset();
        }
        if !self.typing {
            self.entry = "0".to_string();
            self.typing = true;
            return;
        }
        if self.entry.len() <= 1 {
            self.entry = "0".to_string();
            return;
        }
        self.entry.pop();
        if self.entry.is_empty() || matches!(self.entry.as_str(), "-" | "-0") {
            self.entry = "0".to_string();
        }
    }

    pub(super) fn clear_entry(&mut self) {
        let complete = matches!(self.tokens.last(), Some(Token::Value(..) | Token::RParen));
        if self.tokens.is_empty() || self.completed || complete {
            return self.reset();
        }
        self.entry = "0".to_string();
        self.typing = true;
        self.dms_entry = false;
    }

    pub(super) fn toggle_sign(&mut self) {
        if self.typing {
            if self.entry.starts_with('-') {
                self.entry.remove(0);
            } else if self.parse_entry() != Decimal::ZERO {
                self.entry.insert(0, '-');
            }
        } else if self.completed && !self.result.is_zero() {
            self.result = -self.result;
        }
    }
}
