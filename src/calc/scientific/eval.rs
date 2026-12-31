use rust_decimal::{Decimal, MathematicalOps};

use super::super::calculator::CalcError;
use super::super::calculator::CalcError::{DivideByZero, InvalidInput, Overflow};
use super::extended::{log_base, y_root};
use super::tokens::{BinaryOp, Token};

pub(super) fn partial_value(tokens: &[Token]) -> Result<Decimal, CalcError> {
    let last = tokens.iter().rposition(|t| !matches!(t, Token::Op(_)));
    let end = last.map_or(0, |i| i + 1);
    match end {
        0 => Ok(Decimal::ZERO),
        _ => eval_tokens(&tokens[..end]),
    }
}

pub(super) fn eval_tokens(tokens: &[Token]) -> Result<Decimal, CalcError> {
    let mut pos = 0;
    let value = parse_binary(tokens, &mut pos, 0)?;
    (pos == tokens.len()).then_some(value).ok_or(InvalidInput)
}

fn apply_binary(left: Decimal, op: BinaryOp, right: Decimal) -> Result<Decimal, CalcError> {
    match op {
        BinaryOp::Add => left.checked_add(right).ok_or(Overflow),
        BinaryOp::Subtract => left.checked_sub(right).ok_or(Overflow),
        BinaryOp::Multiply => left.checked_mul(right).ok_or(Overflow),
        BinaryOp::Divide if right.is_zero() => Err(DivideByZero),
        BinaryOp::Divide => left.checked_div(right).ok_or(Overflow),
        BinaryOp::Modulo if right.is_zero() => Err(DivideByZero),
        BinaryOp::Modulo => left.checked_rem(right).ok_or(Overflow),
        BinaryOp::Power if left.is_zero() && right.is_sign_negative() => Err(DivideByZero),
        BinaryOp::Power if left.is_sign_negative() && !right.fract().is_zero() => Err(InvalidInput),
        BinaryOp::Power => left.checked_powd(right).ok_or(Overflow),
        BinaryOp::YRoot => y_root(left, right),
        BinaryOp::LogBase => log_base(left, right),
    }
}

fn parse_binary(tokens: &[Token], pos: &mut usize, min_prec: u8) -> Result<Decimal, CalcError> {
    let mut left = parse_atom(tokens, pos)?;
    while let Some(Token::Op(op)) = tokens.get(*pos) {
        let op = *op;
        let prec = op.precedence();
        if prec < min_prec {
            break;
        }
        *pos += 1;
        let next_min = prec + (op != BinaryOp::Power) as u8;
        let right = parse_binary(tokens, pos, next_min)?;
        left = apply_binary(left, op, right)?;
    }
    Ok(left)
}

fn parse_atom(tokens: &[Token], pos: &mut usize) -> Result<Decimal, CalcError> {
    match tokens.get(*pos) {
        Some(Token::Value(value, _)) => {
            *pos += 1;
            Ok(*value)
        }
        Some(Token::LParen) => {
            *pos += 1;
            let value = parse_binary(tokens, pos, 0)?;
            if matches!(tokens.get(*pos), Some(Token::RParen)) {
                *pos += 1;
            }
            Ok(value)
        }
        Some(Token::Op(_)) => Err(InvalidInput),
        Some(Token::RParen) | None => Ok(Decimal::ZERO),
    }
}
