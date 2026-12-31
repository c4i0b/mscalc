use crate::calc::calculator::CalcError::{self, DivideByZero, Overflow, UndefinedResult};
use crate::calc::format::FormatOptions;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base {
    Dec,
    Hex,
    Oct,
    Bin,
}

impl Base {
    pub fn radix(self) -> u32 {
        [10, 16, 8, 2][self as usize]
    }

    pub fn label(self) -> &'static str {
        ["DEC", "HEX", "OCT", "BIN"][self as usize]
    }

    pub fn accessible_label(self) -> &'static str {
        match self {
            Self::Dec => "Decimal",
            Self::Hex => "HexaDecimal",
            Self::Oct => "Octal",
            Self::Bin => "Binary",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BitWidth {
    Byte,
    Word,
    Dword,
    Qword,
}

impl BitWidth {
    pub fn bits(self) -> u32 {
        [8, 16, 32, 64][self as usize]
    }

    pub fn mask(self) -> u64 {
        let bits = self.bits();
        if bits == 64 {
            u64::MAX
        } else {
            (1u64 << bits) - 1
        }
    }

    pub fn label(self) -> &'static str {
        ["BYTE", "WORD", "DWORD", "QWORD"][self as usize]
    }

    pub fn next(self) -> Self {
        match self {
            Self::Qword => Self::Dword,
            Self::Dword => Self::Word,
            Self::Word => Self::Byte,
            Self::Byte => Self::Qword,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShiftMode {
    #[default]
    Arithmetic,
    Logical,
    Rotate,
    RotateThroughCarry,
}

impl ShiftMode {
    pub fn label(self) -> &'static str {
        ["Arithmetic", "Logical", "Rotate", "Rotate through carry"][self as usize]
    }

    pub(crate) fn left_op(self) -> BinaryOp {
        match self {
            Self::Arithmetic | Self::Logical | Self::RotateThroughCarry => BinaryOp::ShiftLeft,
            Self::Rotate => BinaryOp::RotateLeft,
        }
    }

    pub(crate) fn right_op(self) -> BinaryOp {
        match self {
            Self::Arithmetic => BinaryOp::ShiftRight,
            Self::Logical | Self::RotateThroughCarry => BinaryOp::LogicalShiftRight,
            Self::Rotate => BinaryOp::RotateRight,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BinaryOp {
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
    ShiftLeft,
    ShiftRight,
    LogicalShiftRight,
    RotateLeft,
    RotateRight,
}

impl BinaryOp {
    pub(crate) fn symbol(self) -> &'static str {
        [
            "+", "-", "×", "÷", "mod", "&", "|", "^", "NAND", "NOR", "<<", ">>", ">>", "ROL", "ROR",
        ][self as usize]
    }

    pub(crate) fn precedence(self) -> u8 {
        [5, 5, 6, 6, 6, 3, 1, 2, 3, 1, 4, 4, 4, 4, 4][self as usize]
    }
}

pub(crate) fn sign_extend(raw: u64, width: BitWidth) -> i128 {
    let bits = width.bits();
    let masked = raw & width.mask();
    let sign_bit = 1u64 << (bits - 1);
    if masked & sign_bit != 0 {
        masked as i128 - (1i128 << bits)
    } else {
        masked as i128
    }
}

pub(crate) fn to_raw(value: i128, width: BitWidth) -> u64 {
    (value as u64) & width.mask()
}

pub(crate) fn apply_not(operand: u64, width: BitWidth) -> u64 {
    !operand & width.mask()
}

pub(crate) fn format_value(raw: u64, base: Base, width: BitWidth, format: FormatOptions) -> String {
    let masked = raw & width.mask();
    match base {
        Base::Dec => format_integer(sign_extend(masked, width) as i64, format),
        Base::Hex => {
            let digits = format!("{masked:X}");
            if format.grouping {
                group_from_right(&digits, 4)
            } else {
                digits
            }
        }
        Base::Oct => {
            let digits = format!("{masked:o}");
            if format.grouping {
                group_from_right(&digits, 3)
            } else {
                digits
            }
        }
        Base::Bin => format_binary(masked, format),
    }
}

pub(crate) fn format_raw_value(raw: u64, base: Base, width: BitWidth) -> String {
    let masked = raw & width.mask();
    match base {
        Base::Dec => sign_extend(masked, width).to_string(),
        Base::Hex => format!("{masked:X}"),
        Base::Oct => format!("{masked:o}"),
        Base::Bin => format!("{masked:b}"),
    }
}

fn format_binary(masked: u64, format: FormatOptions) -> String {
    let mut digits = format!("{masked:b}");
    if masked != 0 {
        let remainder = digits.len() % 4;
        if remainder != 0 {
            let mut padded = String::with_capacity(digits.len() + 4 - remainder);
            for _ in 0..(4 - remainder) {
                padded.push('0');
            }
            padded.push_str(&digits);
            digits = padded;
        }
    }
    if format.grouping {
        group_from_right(&digits, 4)
    } else {
        digits
    }
}

fn group_from_right(digits: &str, group: usize) -> String {
    if digits.len() <= group {
        return digits.to_string();
    }
    let mut out = String::with_capacity(digits.len() + digits.len() / group);
    let remainder = digits.len() % group;
    for (index, ch) in digits.chars().enumerate() {
        if index > 0
            && (index == remainder
                || (index > remainder && (index - remainder).is_multiple_of(group)))
        {
            out.push(' ');
        }
        out.push(ch);
    }
    out
}

fn format_integer(value: i64, format: FormatOptions) -> String {
    if value == 0 {
        return "0".to_string();
    }
    let digits = value.unsigned_abs().to_string();
    let mut out = String::new();
    if value < 0 {
        out.push('-');
    }
    if !format.grouping {
        out.push_str(&digits);
        return out;
    }
    let len = digits.len();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (len - index) % 3 == 0 {
            out.push(format.group_separator);
        }
        out.push(ch);
    }
    out
}

pub(crate) fn apply_binary(
    left: u64,
    op: BinaryOp,
    right: u64,
    width: BitWidth,
) -> Result<u64, CalcError> {
    let mask = width.mask();
    let left = left & mask;
    let right = right & mask;
    match op {
        BinaryOp::Add => Ok(left.wrapping_add(right) & mask),
        BinaryOp::Subtract => Ok(left.wrapping_sub(right) & mask),
        BinaryOp::Multiply => Ok(left.wrapping_mul(right) & mask),
        BinaryOp::Divide => divide(left, right, width),
        BinaryOp::Modulo => modulo(left, right, width),
        BinaryOp::BitAnd => Ok((left & right) & mask),
        BinaryOp::BitOr => Ok((left | right) & mask),
        BinaryOp::BitXor => Ok((left ^ right) & mask),
        BinaryOp::BitNand => Ok(!(left & right) & mask),
        BinaryOp::BitNor => Ok(!(left | right) & mask),
        BinaryOp::ShiftLeft => shift_left(left, right, width),
        BinaryOp::ShiftRight => shift_right(left, right, width),
        BinaryOp::LogicalShiftRight => logical_shift_right(left, right, width),
        BinaryOp::RotateLeft => Ok(rotate_left(left, right, width)),
        BinaryOp::RotateRight => Ok(rotate_right(left, right, width)),
    }
}

fn divide(left: u64, right: u64, width: BitWidth) -> Result<u64, CalcError> {
    let lhs = sign_extend(left, width);
    let rhs = sign_extend(right, width);
    if rhs == 0 {
        return Err(DivideByZero);
    }
    let min = -(1i128 << (width.bits() - 1));
    if lhs == min && rhs == -1 {
        return Err(Overflow);
    }
    Ok(to_raw(lhs / rhs, width))
}

fn modulo(left: u64, right: u64, width: BitWidth) -> Result<u64, CalcError> {
    let lhs = sign_extend(left, width);
    let rhs = sign_extend(right, width);
    if rhs == 0 {
        return Err(DivideByZero);
    }
    Ok(to_raw(lhs % rhs, width))
}

fn shift_left(left: u64, count: u64, width: BitWidth) -> Result<u64, CalcError> {
    if count >= u64::from(width.bits()) {
        return Err(UndefinedResult);
    }
    Ok((left << count) & width.mask())
}

fn shift_right(left: u64, count: u64, width: BitWidth) -> Result<u64, CalcError> {
    let bits = width.bits();
    if count >= u64::from(bits) {
        return Err(UndefinedResult);
    }
    let signed = sign_extend(left, width);
    Ok(to_raw(signed >> count, width))
}

fn logical_shift_right(left: u64, count: u64, width: BitWidth) -> Result<u64, CalcError> {
    if count >= u64::from(width.bits()) {
        return Err(UndefinedResult);
    }
    Ok((left & width.mask()) >> count)
}

fn rotate_left(left: u64, count: u64, width: BitWidth) -> u64 {
    let bits = width.bits();
    let value = left & width.mask();
    let shift = (count % u64::from(bits)) as u32;
    if shift == 0 {
        return value;
    }
    ((value << shift) | (value >> (bits - shift))) & width.mask()
}

fn rotate_right(left: u64, count: u64, width: BitWidth) -> u64 {
    let bits = width.bits();
    let value = left & width.mask();
    let shift = (count % u64::from(bits)) as u32;
    if shift == 0 {
        return value;
    }
    ((value >> shift) | (value << (bits - shift))) & width.mask()
}
