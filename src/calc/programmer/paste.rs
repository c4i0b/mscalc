use crate::calc::calculator::CalcError::{self, InvalidInput};

use super::{Base, BitWidth, Programmer};

impl Programmer {
    pub fn parse_paste(&self, text: &str) -> Result<u64, CalcError> {
        parse_pasted(text, self.base, self.width)
    }

    pub fn paste(&mut self, text: &str) {
        match self.parse_paste(text) {
            Ok(value) => {
                if self.error.is_some() {
                    self.reset();
                }
                self.prepare_entry();
                self.entry = value;
            }
            Err(error) => self.set_error(error),
        }
    }
}

fn parse_pasted(text: &str, base: Base, width: BitWidth) -> Result<u64, CalcError> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(InvalidInput);
    }
    let mut body = trimmed;
    let mut negative = false;
    if let Some(rest) = body.strip_prefix('-') {
        if base != Base::Dec || rest.is_empty() {
            return Err(InvalidInput);
        }
        negative = true;
        body = rest;
    } else if let Some(rest) = body.strip_prefix('+') {
        if base != Base::Dec || rest.is_empty() {
            return Err(InvalidInput);
        }
        body = rest;
    }
    let (_, suffix) = notation(base);
    let mut has_prefix = false;
    let bytes = body.as_bytes();
    if bytes.len() >= 2 && bytes[0] == b'0' {
        let marker = bytes[1].to_ascii_lowercase();
        if let Some(prefix_base) = prefix_base(marker) {
            let rest = &body[2..];
            if prefix_base == base {
                has_prefix = true;
                body = rest;
            } else if parse_digits(rest, prefix_base).is_ok() {
                return Err(InvalidInput);
            }
        }
    }
    let mut has_suffix = false;
    if body.len() > 1 {
        let last = *body.as_bytes().last().unwrap_or(&0);
        if last.eq_ignore_ascii_case(&suffix) {
            has_suffix = true;
            body = &body[..body.len() - 1];
        }
    }
    if has_prefix && has_suffix {
        return Err(InvalidInput);
    }
    let value = parse_digits(body, base)?;
    match_base_bounds(value, negative, base, width)
}

fn prefix_base(marker: u8) -> Option<Base> {
    match marker {
        b'x' => Some(Base::Hex),
        b'd' => Some(Base::Dec),
        b'o' => Some(Base::Oct),
        b'b' => Some(Base::Bin),
        _ => None,
    }
}

fn notation(base: Base) -> (u8, u8) {
    match base {
        Base::Dec => (b'd', b'd'),
        Base::Hex => (b'x', b'h'),
        Base::Oct => (b'o', b'o'),
        Base::Bin => (b'b', b'b'),
    }
}

fn parse_digits(body: &str, base: Base) -> Result<u128, CalcError> {
    let radix = u128::from(base.radix());
    let mut value = 0u128;
    let mut previous_digit = false;
    for ch in body.chars() {
        if ch == '_' {
            if !previous_digit {
                return Err(InvalidInput);
            }
            previous_digit = false;
            continue;
        }
        let digit = digit_value(base, ch).ok_or(InvalidInput)?;
        value = value
            .checked_mul(radix)
            .and_then(|current| current.checked_add(u128::from(digit)))
            .ok_or(InvalidInput)?;
        previous_digit = true;
    }
    if !previous_digit {
        return Err(InvalidInput);
    }
    Ok(value)
}

fn digit_value(base: Base, ch: char) -> Option<u8> {
    let digit = match ch {
        '0'..='9' => ch as u8 - b'0',
        'a'..='f' => ch as u8 - b'a' + 10,
        'A'..='F' => ch as u8 - b'A' + 10,
        _ => return None,
    };
    (u32::from(digit) < base.radix()).then_some(digit)
}

fn match_base_bounds(
    value: u128,
    negative: bool,
    base: Base,
    width: BitWidth,
) -> Result<u64, CalcError> {
    let bits = width.bits();
    let mask = width.mask();
    if base != Base::Dec {
        return (value <= u128::from(mask))
            .then_some(value as u64)
            .ok_or(InvalidInput);
    }
    let limit = 1u128 << (bits - 1);
    if negative {
        if value > limit {
            return Err(InvalidInput);
        }
        Ok(0u64.wrapping_sub(value as u64) & mask)
    } else {
        if value >= limit {
            return Err(InvalidInput);
        }
        Ok(value as u64)
    }
}
