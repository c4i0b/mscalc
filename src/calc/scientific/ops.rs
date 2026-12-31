use rust_decimal::Decimal;

use super::super::calculator::Action;
use super::super::format::format_decimal;
use super::Scientific;
use super::actions::ScientificAction;
use super::eval::eval_tokens;
use super::history::{history_expression, is_plain_literal};
use super::tokens::{BinaryOp, Token, has_unclosed_paren, matching_open_paren, render_tokens};
use super::unary::{UnaryAction, apply_unary_action, format_unary_action};

impl Scientific {
    pub(super) fn apply_operator(&mut self, op: BinaryOp) {
        if self.completed {
            let value = self.result;
            self.tokens.clear();
            self.completed = false;
            self.result = Decimal::ZERO;
            self.push_formatted(value);
            self.end_entry();
        } else if self.typing {
            let value = match self.try_parse_entry() {
                Ok(value) => value,
                Err(error) => return self.set_error(error),
            };
            self.push_formatted(value);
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

    pub(super) fn insert_constant(&mut self, value: Decimal) {
        self.reset_if_after_atom();
        self.push_formatted(value);
        self.end_entry();
    }

    pub(super) fn open_paren(&mut self) {
        self.reset_if_after_atom();
        self.tokens.push(Token::LParen);
        self.end_entry();
    }

    pub(super) fn close_paren(&mut self) {
        if self.completed || !has_unclosed_paren(&self.tokens) {
            return;
        }
        if self.typing {
            let value = match self.try_parse_entry() {
                Ok(value) => value,
                Err(error) => return self.set_error(error),
            };
            self.push_formatted(value);
        }
        if matches!(self.tokens.last(), Some(Token::Value(..) | Token::RParen)) {
            self.tokens.push(Token::RParen);
        }
        self.end_entry();
    }

    pub(super) fn unary(&mut self, action: Action) {
        self.unary_action(UnaryAction::Base(action));
    }

    pub(super) fn unary_extension(&mut self, action: ScientificAction) {
        self.unary_action(UnaryAction::Extra(action));
    }

    pub(super) fn apply_extra_operator(&mut self, action: ScientificAction) {
        let op = match action {
            ScientificAction::YRoot => BinaryOp::YRoot,
            ScientificAction::LogBase => BinaryOp::LogBase,
            _ => unreachable!(),
        };
        self.apply_operator(op);
    }

    fn unary_action(&mut self, action: UnaryAction) {
        if self.completed {
            let inner = render_tokens(&self.tokens);
            let Some(computed) = self.evaluate_unary(action, self.result) else {
                return;
            };
            self.tokens.clear();
            self.push_unary_token(action, computed, &inner);
            self.result = computed;
            self.end_entry();
            return;
        }
        if self.typing {
            let value = match self.try_parse_entry() {
                Ok(value) => value,
                Err(error) => return self.set_error(error),
            };
            let inner = format_decimal(value, self.format);
            let Some(computed) = self.evaluate_unary(action, value) else {
                return;
            };
            self.push_unary_token(action, computed, &inner);
            self.end_entry();
            return;
        }
        match self.tokens.last() {
            Some(Token::Value(..)) => {
                let Some(Token::Value(value, text)) = self.tokens.pop() else {
                    return;
                };
                let Some(computed) = self.evaluate_unary(action, value) else {
                    return;
                };
                self.push_unary_token(action, computed, &text);
                self.end_entry();
            }
            Some(Token::RParen) => {
                let Some(start) = matching_open_paren(&self.tokens) else {
                    return;
                };
                let value = match eval_tokens(&self.tokens[start..]) {
                    Ok(value) => value,
                    Err(error) => return self.set_error(error),
                };
                let inner = render_tokens(&self.tokens[start + 1..self.tokens.len() - 1]);
                let Some(computed) = self.evaluate_unary(action, value) else {
                    return;
                };
                self.tokens.truncate(start);
                self.push_unary_token(action, computed, &inner);
                self.end_entry();
            }
            _ => {}
        }
    }

    pub(super) fn equals(&mut self) {
        if self.completed {
            return;
        }
        let mut eval = self.tokens.clone();
        if self.typing {
            let value = match self.try_parse_entry() {
                Ok(value) => value,
                Err(error) => return self.set_error(error),
            };
            let text = format_decimal(value, self.format);
            eval.push(Token::Value(value, text));
        }
        while matches!(eval.last(), Some(Token::Op(_))) {
            eval.pop();
        }
        match eval_tokens(&eval) {
            Ok(value) => {
                let record = !is_plain_literal(&eval, value, self.format);
                let expression = history_expression(&eval);
                self.tokens = eval;
                self.completed = true;
                self.result = value;
                self.end_entry();
                if record {
                    self.record_history(expression, value);
                }
            }
            Err(error) => self.set_error(error),
        }
    }

    fn evaluate_unary(&mut self, action: UnaryAction, operand: Decimal) -> Option<Decimal> {
        match apply_unary_action(action, operand, self.angle_unit) {
            Ok(value) => Some(value),
            Err(error) => {
                self.set_error(error);
                None
            }
        }
    }

    fn push_unary_token(&mut self, action: UnaryAction, value: Decimal, inner: &str) {
        let text = format_unary_action(action, inner);
        self.tokens.push(Token::Value(value, text));
    }
}
