use crate::calc::calculator::CalcError::{self, InvalidInput};

use super::ops::{BinaryOp, apply_binary, apply_not};
use super::parser::{Token, eval_tokens, last_operation, parens_balanced, unmatched_open};
use super::{Programmer, ProgrammerAction, resize};

impl Programmer {
    pub fn handle(&mut self, action: ProgrammerAction) {
        if self.error.is_some() {
            match action {
                ProgrammerAction::Digit(digit) => {
                    self.reset();
                    self.input_digit(digit);
                }
                ProgrammerAction::Clear | ProgrammerAction::ClearEntry => self.reset(),
                ProgrammerAction::SetBase(base) => {
                    self.reset();
                    self.base = base;
                }
                ProgrammerAction::SetWidth(width) => {
                    self.reset();
                    self.set_width(width);
                }
                ProgrammerAction::SetShiftMode(mode) => {
                    self.reset();
                    self.shift_mode = mode;
                }
                ProgrammerAction::ToggleBit(index) => {
                    self.reset();
                    self.toggle_bit(index);
                }
                _ => {}
            }
            return;
        }
        match action {
            ProgrammerAction::Digit(digit) => self.input_digit(digit),
            ProgrammerAction::SetBase(base) => self.base = base,
            ProgrammerAction::SetWidth(width) => self.set_width(width),
            ProgrammerAction::SetShiftMode(mode) => self.shift_mode = mode,
            ProgrammerAction::Clear => self.reset(),
            ProgrammerAction::ClearEntry => self.clear_entry(),
            ProgrammerAction::Backspace => self.backspace(),
            ProgrammerAction::ToggleSign => self.toggle_sign(),
            ProgrammerAction::ToggleBit(index) => self.toggle_bit(index),
            ProgrammerAction::Add => self.apply_operator(BinaryOp::Add),
            ProgrammerAction::Subtract => self.apply_operator(BinaryOp::Subtract),
            ProgrammerAction::Multiply => self.apply_operator(BinaryOp::Multiply),
            ProgrammerAction::Divide => self.apply_operator(BinaryOp::Divide),
            ProgrammerAction::Modulo => self.apply_operator(BinaryOp::Modulo),
            ProgrammerAction::BitAnd => self.apply_operator(BinaryOp::BitAnd),
            ProgrammerAction::BitOr => self.apply_operator(BinaryOp::BitOr),
            ProgrammerAction::BitXor => self.apply_operator(BinaryOp::BitXor),
            ProgrammerAction::BitNand => self.apply_operator(BinaryOp::BitNand),
            ProgrammerAction::BitNor => self.apply_operator(BinaryOp::BitNor),
            ProgrammerAction::BitNot => self.bit_not(),
            ProgrammerAction::ShiftLeft => self.apply_operator(self.shift_mode.left_op()),
            ProgrammerAction::ShiftRight => self.apply_operator(self.shift_mode.right_op()),
            ProgrammerAction::RotateLeft => self.apply_operator(BinaryOp::RotateLeft),
            ProgrammerAction::RotateRight => self.apply_operator(BinaryOp::RotateRight),
            ProgrammerAction::RotateLeftByOne => self.rotate_by_one(true),
            ProgrammerAction::RotateRightByOne => self.rotate_by_one(false),
            ProgrammerAction::RotateLeftThroughCarryByOne => self.rotate_through_carry_by_one(true),
            ProgrammerAction::RotateRightThroughCarryByOne => {
                self.rotate_through_carry_by_one(false)
            }
            ProgrammerAction::MemoryClear
            | ProgrammerAction::MemoryRecall
            | ProgrammerAction::MemoryStore
            | ProgrammerAction::MemoryAdd
            | ProgrammerAction::MemorySubtract => self.memory_action(action),
            ProgrammerAction::Equals => self.equals(),
            ProgrammerAction::OpenParen => self.open_paren(),
            ProgrammerAction::CloseParen => self.close_paren(),
        }
    }

    pub(super) fn start_new_expression(&mut self) {
        self.tokens.clear();
        self.completed = false;
        self.result = 0;
        self.last_op = None;
        self.entry = 0;
        self.typing = true;
    }

    pub(super) fn end_entry(&mut self) {
        self.typing = false;
        self.entry = 0;
    }

    pub(super) fn set_error(&mut self, error: CalcError) {
        self.reset();
        self.error = Some(error);
    }

    pub(super) fn set_width(&mut self, width: super::BitWidth) {
        let old = self.width;
        if old == width {
            return;
        }
        self.width = width;
        self.entry = resize(self.entry, old, width);
        self.result = resize(self.result, old, width);
        self.memory.resize(old, width);
        for token in &mut self.tokens {
            match token {
                Token::Value(value) | Token::Not(value) => *value = resize(*value, old, width),
                Token::Op(_) | Token::LParen | Token::RParen => {}
            }
        }
        if let Some((op, operand)) = self.last_op {
            self.last_op = Some((op, resize(operand, old, width)));
        }
    }

    pub(super) fn prepare_entry(&mut self) {
        if self.completed {
            self.start_new_expression();
        } else if !self.typing {
            if !matches!(self.tokens.last(), Some(Token::Op(_) | Token::LParen)) {
                self.tokens.clear();
            }
            self.entry = 0;
            self.typing = true;
        }
    }

    fn input_digit(&mut self, digit: u8) {
        if digit > 15 || u32::from(digit) >= self.base.radix() {
            return;
        }
        self.prepare_entry();
        let radix = u128::from(self.base.radix());
        let mask = self.width.mask();
        if self.base == super::Base::Dec {
            let bits = self.width.bits();
            let sign_bit = 1u64 << (bits - 1);
            let negative = self.entry & sign_bit != 0;
            if negative {
                let magnitude = self.entry.wrapping_neg() & mask;
                let candidate = u128::from(magnitude) * radix + u128::from(digit);
                if candidate <= 1u128 << (bits - 1) {
                    self.entry = 0u64.wrapping_sub(candidate as u64) & mask;
                }
            } else {
                let candidate = u128::from(self.entry) * radix + u128::from(digit);
                if candidate < 1u128 << (bits - 1) {
                    self.entry = candidate as u64;
                }
            }
            return;
        }
        let candidate = u128::from(self.entry) * radix + u128::from(digit);
        if candidate <= u128::from(mask) {
            self.entry = candidate as u64;
        }
    }

    fn backspace(&mut self) {
        if self.completed
            || (!self.typing && !matches!(self.tokens.last(), Some(Token::Op(_) | Token::LParen)))
        {
            return self.reset();
        }
        if !self.typing {
            self.entry = 0;
            self.typing = true;
            return;
        }
        let radix = u64::from(self.base.radix());
        let mask = self.width.mask();
        if self.base == super::Base::Dec && self.entry & (1u64 << (self.width.bits() - 1)) != 0 {
            let magnitude = self.entry.wrapping_neg() & mask;
            let reduced = magnitude / radix;
            self.entry = 0u64.wrapping_sub(reduced) & mask;
        } else {
            self.entry = (self.entry / radix) & mask;
        }
    }

    fn clear_entry(&mut self) {
        let complete = matches!(
            self.tokens.last(),
            Some(Token::Value(_) | Token::Not(_) | Token::RParen)
        );
        if self.tokens.is_empty() || self.completed || complete {
            return self.reset();
        }
        self.entry = 0;
        self.typing = true;
    }

    fn toggle_sign(&mut self) {
        let mask = self.width.mask();
        if self.typing {
            self.entry = self.entry.wrapping_neg() & mask;
        } else if self.completed {
            let next = self.result.wrapping_neg() & mask;
            if next != self.result {
                self.result = next;
                self.tokens.clear();
                self.tokens.push(Token::Value(next));
            }
        }
    }

    fn toggle_bit(&mut self, index: u8) {
        if u32::from(index) >= self.width.bits() {
            return;
        }
        let bit = 1u64 << index;
        let mask = self.width.mask();
        if self.completed {
            let next = (self.result ^ bit) & mask;
            self.result = next;
            self.tokens.clear();
            self.tokens.push(Token::Value(next));
            self.end_entry();
            return;
        }
        let toggled = (self.current_value() ^ bit) & mask;
        self.prepare_entry();
        self.entry = toggled;
    }

    fn apply_operator(&mut self, op: BinaryOp) {
        self.last_op = None;
        if self.completed {
            let value = self.result;
            self.tokens.clear();
            self.tokens.push(Token::Value(value));
            self.completed = false;
            self.result = 0;
            self.end_entry();
        } else if self.typing {
            let value = self.entry;
            self.tokens.push(Token::Value(value));
            self.end_entry();
        }
        if matches!(self.tokens.last(), Some(Token::Op(_))) {
            self.tokens.pop();
        } else if matches!(self.tokens.last(), Some(Token::LParen)) {
            return;
        }
        self.tokens.push(Token::Op(op));
        self.end_entry();
    }

    fn bit_not(&mut self) {
        self.last_op = None;
        let mask = self.width.mask();
        if self.completed {
            let operand = self.result & mask;
            self.tokens.clear();
            self.tokens.push(Token::Not(operand));
            self.result = apply_not(operand, self.width);
            self.end_entry();
            return;
        }
        if self.typing {
            let operand = self.entry & mask;
            self.tokens.push(Token::Not(operand));
            self.end_entry();
            return;
        }
        match self.tokens.last().copied() {
            Some(Token::Value(value)) => {
                self.tokens.pop();
                self.tokens.push(Token::Not(value));
            }
            Some(Token::Not(operand)) => {
                self.tokens.pop();
                self.tokens.push(Token::Value(operand));
            }
            Some(Token::RParen) => match eval_tokens(&self.tokens, self.width) {
                Ok(value) => {
                    self.tokens.clear();
                    self.tokens.push(Token::Not(value));
                }
                Err(error) => return self.set_error(error),
            },
            _ => {}
        }
        self.end_entry();
    }

    fn rotate_by_one(&mut self, left: bool) {
        let width = self.width;
        let mask = width.mask();
        let value = self.current_value() & mask;
        let bits = width.bits();
        let (rotated, carry) = if left {
            let msb = (value >> (bits - 1)) & 1;
            (((value << 1) | msb) & mask, msb == 1)
        } else {
            let lsb = value & 1;
            (((value >> 1) | (lsb << (bits - 1))) & mask, lsb == 1)
        };
        self.apply_rotation(rotated, carry);
    }

    fn rotate_through_carry_by_one(&mut self, left: bool) {
        let width = self.width;
        let mask = width.mask();
        let value = self.current_value() & mask;
        let bits = width.bits();
        let incoming = u64::from(self.carry);
        let (rotated, carry) = if left {
            let msb = (value >> (bits - 1)) & 1;
            (((value << 1) & mask) | incoming, msb == 1)
        } else {
            let lsb = value & 1;
            (((value >> 1) | (incoming << (bits - 1))) & mask, lsb == 1)
        };
        self.apply_rotation(rotated, carry);
    }

    fn apply_rotation(&mut self, rotated: u64, carry: bool) {
        self.last_op = None;
        self.carry = carry;
        if self.completed {
            self.result = rotated;
            self.tokens.clear();
            self.tokens.push(Token::Value(rotated));
            self.end_entry();
        } else if self.typing {
            self.entry = rotated;
        } else {
            self.tokens.push(Token::Value(rotated));
            self.end_entry();
        }
    }

    fn equals(&mut self) {
        if self.completed {
            if let Some((op, operand)) = self.last_op {
                let left = self.result;
                match apply_binary(left, op, operand, self.width) {
                    Ok(value) => {
                        self.tokens.clear();
                        self.tokens.push(Token::Value(left));
                        self.tokens.push(Token::Op(op));
                        self.tokens.push(Token::Value(operand));
                        self.result = value;
                        self.end_entry();
                    }
                    Err(error) => self.set_error(error),
                }
            }
            return;
        }
        if !self.typing && matches!(self.tokens.last(), Some(Token::Op(_))) {
            let Some(Token::Op(op)) = self.tokens.pop() else {
                return;
            };
            let left = match eval_tokens(&self.tokens, self.width) {
                Ok(value) => value,
                Err(error) => return self.set_error(error),
            };
            self.tokens.push(Token::Op(op));
            self.tokens.push(Token::Value(left));
            self.close_open_parens();
            match apply_binary(left, op, left, self.width) {
                Ok(value) => {
                    self.last_op = Some((op, left));
                    self.completed = true;
                    self.result = value;
                    self.end_entry();
                }
                Err(error) => self.set_error(error),
            }
            return;
        }
        let mut eval = self.tokens.clone();
        if self.typing {
            eval.push(Token::Value(self.entry));
        }
        while matches!(eval.last(), Some(Token::Op(_))) {
            eval.pop();
        }
        while unmatched_open(&eval) > 0 {
            eval.push(Token::RParen);
        }
        if !parens_balanced(&eval) {
            return self.set_error(InvalidInput);
        }
        match eval_tokens(&eval, self.width) {
            Ok(value) => {
                self.last_op = last_operation(&eval, self.width);
                self.tokens = eval;
                self.completed = true;
                self.result = value;
                self.end_entry();
            }
            Err(error) => self.set_error(error),
        }
    }

    fn close_open_parens(&mut self) {
        for _ in 0..unmatched_open(&self.tokens) {
            self.tokens.push(Token::RParen);
        }
    }

    fn open_paren(&mut self) {
        if self.completed {
            let value = self.result;
            self.tokens.clear();
            self.tokens.push(Token::Value(value));
            self.completed = false;
            self.result = 0;
            self.last_op = None;
            self.tokens.push(Token::Op(BinaryOp::Multiply));
            self.tokens.push(Token::LParen);
            self.end_entry();
            return;
        }
        if self.typing {
            if self.entry != 0 {
                self.tokens.push(Token::Value(self.entry));
                self.tokens.push(Token::Op(BinaryOp::Multiply));
            } else if matches!(
                self.tokens.last(),
                Some(Token::Value(_) | Token::Not(_) | Token::RParen)
            ) {
                self.tokens.push(Token::Op(BinaryOp::Multiply));
            }
            self.tokens.push(Token::LParen);
            self.end_entry();
            return;
        }
        if matches!(
            self.tokens.last(),
            Some(Token::Value(_) | Token::Not(_) | Token::RParen)
        ) {
            self.tokens.push(Token::Op(BinaryOp::Multiply));
        }
        self.tokens.push(Token::LParen);
        self.end_entry();
    }

    fn close_paren(&mut self) {
        if self.completed || unmatched_open(&self.tokens) == 0 {
            return;
        }
        if self.typing {
            self.tokens.push(Token::Value(self.entry));
        }
        if matches!(
            self.tokens.last(),
            Some(Token::Value(_) | Token::Not(_) | Token::RParen)
        ) {
            self.tokens.push(Token::RParen);
            self.end_entry();
        }
    }
}
