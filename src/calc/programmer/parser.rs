use crate::calc::calculator::CalcError::{self, InvalidInput};
use crate::calc::format::FormatOptions;

use super::ops::{Base, BinaryOp, BitWidth, apply_binary, apply_not, format_value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Token {
    Value(u64),
    Not(u64),
    Op(BinaryOp),
    LParen,
    RParen,
}

pub(crate) fn render_tokens(
    tokens: &[Token],
    base: Base,
    width: BitWidth,
    format: FormatOptions,
) -> String {
    let mut out = String::new();
    for token in tokens {
        match token {
            Token::Value(value) => {
                out.push_str(&format_value(*value, base, width, format));
                out.push(' ');
            }
            Token::Not(operand) => {
                out.push_str(&format!(
                    "~({}) ",
                    format_value(*operand, base, width, format)
                ));
            }
            Token::Op(op) => {
                out.push_str(op.symbol());
                out.push(' ');
            }
            Token::LParen => out.push('('),
            Token::RParen => {
                out.truncate(out.trim_end().len());
                out.push_str(") ");
            }
        }
    }
    out.trim_end().to_string()
}

pub(crate) fn eval_tokens(tokens: &[Token], width: BitWidth) -> Result<u64, CalcError> {
    let mut pos = 0;
    let value = parse_binary(tokens, &mut pos, 0, width)?;
    (pos == tokens.len()).then_some(value).ok_or(InvalidInput)
}

pub(crate) fn last_operation(tokens: &[Token], width: BitWidth) -> Option<(BinaryOp, u64)> {
    let index = tokens.iter().rposition(|t| matches!(t, Token::Op(_)))?;
    let Token::Op(op) = tokens[index] else {
        return None;
    };
    let mut pos = 0;
    let operand = parse_atom(&tokens[index + 1..], &mut pos, width).ok()?;
    let trailing_parens = tokens[index + 1..][pos..]
        .iter()
        .all(|t| matches!(t, Token::RParen));
    trailing_parens.then_some((op, operand))
}

pub(crate) fn partial_value(tokens: &[Token], width: BitWidth) -> Result<u64, CalcError> {
    let last = tokens.iter().rposition(|t| !matches!(t, Token::Op(_)));
    let end = last.map_or(0, |index| index + 1);
    if end == 0 {
        return Ok(0);
    }
    eval_tokens(&tokens[..end], width)
}

pub(crate) fn parens_balanced(tokens: &[Token]) -> bool {
    let mut depth = 0i32;
    for token in tokens {
        match token {
            Token::LParen => depth += 1,
            Token::RParen => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0
}

pub(crate) fn unmatched_open(tokens: &[Token]) -> usize {
    let mut depth = 0i32;
    for token in tokens {
        match token {
            Token::LParen => depth += 1,
            Token::RParen => depth = (depth - 1).max(0),
            _ => {}
        }
    }
    depth as usize
}

fn parse_binary(
    tokens: &[Token],
    pos: &mut usize,
    min_prec: u8,
    width: BitWidth,
) -> Result<u64, CalcError> {
    let mut left = parse_atom(tokens, pos, width)?;
    while let Some(Token::Op(op)) = tokens.get(*pos) {
        let op = *op;
        let prec = op.precedence();
        if prec < min_prec {
            break;
        }
        *pos += 1;
        let right = parse_binary(tokens, pos, prec + 1, width)?;
        left = apply_binary(left, op, right, width)?;
    }
    Ok(left)
}

fn parse_atom(tokens: &[Token], pos: &mut usize, width: BitWidth) -> Result<u64, CalcError> {
    match tokens.get(*pos) {
        Some(Token::Value(value)) => {
            *pos += 1;
            Ok(*value & width.mask())
        }
        Some(Token::Not(operand)) => {
            *pos += 1;
            Ok(apply_not(*operand, width))
        }
        Some(Token::LParen) => {
            *pos += 1;
            let value = parse_binary(tokens, pos, 0, width)?;
            if matches!(tokens.get(*pos), Some(Token::RParen)) {
                *pos += 1;
            }
            Ok(value)
        }
        Some(Token::Op(_) | Token::RParen) | None => Err(InvalidInput),
    }
}
