use rust_decimal::Decimal;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Power,
    YRoot,
    LogBase,
    Modulo,
}

impl BinaryOp {
    pub(super) fn symbol(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Subtract => "-",
            Self::Multiply => "×",
            Self::Divide => "÷",
            Self::Power => "^",
            Self::YRoot => "ʸ√",
            Self::LogBase => "log_y",
            Self::Modulo => "mod",
        }
    }

    pub(super) fn precedence(self) -> u8 {
        match self {
            Self::Add | Self::Subtract => 1,
            Self::Multiply | Self::Divide | Self::Modulo => 2,
            Self::Power | Self::YRoot | Self::LogBase => 3,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Token {
    Value(Decimal, String),
    Op(BinaryOp),
    LParen,
    RParen,
}

pub(super) fn render_tokens(tokens: &[Token]) -> String {
    let mut out = String::new();
    for token in tokens {
        match token {
            Token::Value(_, text) => out.push_str(&format!("{text} ")),
            Token::Op(op) => out.push_str(&format!("{} ", op.symbol())),
            Token::LParen => out.push('('),
            Token::RParen => {
                out.truncate(out.trim_end().len());
                out.push_str(") ");
            }
        }
    }
    out.trim_end().to_string()
}

pub(super) fn has_unclosed_paren(tokens: &[Token]) -> bool {
    tokens.iter().fold(0i32, |depth, token| match token {
        Token::LParen => depth + 1,
        Token::RParen if depth > 0 => depth - 1,
        Token::RParen => 0,
        _ => depth,
    }) > 0
}

pub(super) fn matching_open_paren(tokens: &[Token]) -> Option<usize> {
    if !matches!(tokens.last(), Some(Token::RParen)) {
        return None;
    }
    let mut depth = 0usize;
    for (index, token) in tokens.iter().enumerate().rev() {
        match token {
            Token::RParen => depth += 1,
            Token::LParen => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
    }
    None
}
