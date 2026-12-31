use super::GraphError;
use super::functions::Function;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompareOp {
    Ge,
    Le,
    Gt,
    Lt,
}

impl CompareOp {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Ge => ">=",
            Self::Le => "<=",
            Self::Gt => ">",
            Self::Lt => "<",
        }
    }

    pub const fn includes_equality(self) -> bool {
        matches!(self, Self::Ge | Self::Le)
    }

    pub fn holds(self, left: f64, right: f64) -> bool {
        match self {
            Self::Ge => left >= right,
            Self::Le => left <= right,
            Self::Gt => left > right,
            Self::Lt => left < right,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Expr {
    Number(f64),
    Variable,
    VariableY,
    Neg(Box<Expr>),
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
    Call(Function, Vec<Expr>),
    Compare(CompareOp, Box<Expr>, Box<Expr>),
    Equal(Box<Expr>, Box<Expr>),
}

impl Expr {
    pub(super) fn comparison_op(&self) -> Option<CompareOp> {
        match self {
            Expr::Compare(op, _, _) => Some(*op),
            _ => None,
        }
    }

    pub(super) fn is_equal(&self) -> bool {
        matches!(self, Expr::Equal(_, _))
    }

    pub(super) fn contains_y(&self) -> bool {
        match self {
            Expr::VariableY => true,
            Expr::Number(_) | Expr::Variable => false,
            Expr::Neg(inner) => inner.contains_y(),
            Expr::Binary(_, left, right)
            | Expr::Compare(_, left, right)
            | Expr::Equal(left, right) => left.contains_y() || right.contains_y(),
            Expr::Call(_, args) => args.iter().any(Expr::contains_y),
        }
    }

    /// Returns the right-hand side for an equation explicitly solved for `y`.
    pub(super) fn explicit_y_rhs(&self) -> Option<&Expr> {
        match self {
            Expr::Equal(left, right) => {
                let left_is_y = matches!(left.as_ref(), Expr::VariableY);
                let right_is_y = matches!(right.as_ref(), Expr::VariableY);
                if left_is_y && !right.contains_y() {
                    Some(right)
                } else if right_is_y && !left.contains_y() {
                    Some(left)
                } else {
                    None
                }
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
    Comma,
    Ge,
    Le,
    Gt,
    Lt,
    Equal,
}

pub(super) fn parse(input: &str) -> Result<Expr, GraphError> {
    let tokens = tokenize(input)?;
    if tokens.is_empty() {
        return Err(GraphError::Parse("expression is empty".to_string()));
    }
    let mut parser = Parser { tokens, pos: 0 };
    let expression = parser.parse_equality()?;
    if let Some(token) = parser.peek() {
        return Err(GraphError::Parse(format!(
            "unexpected {}; expected end of expression",
            describe(token)
        )));
    }
    Ok(expression)
}

fn tokenize(input: &str) -> Result<Vec<Token>, GraphError> {
    let chars: Vec<char> = input.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        let character = chars[index];
        if character.is_whitespace() {
            index += 1;
            continue;
        }
        let token = match character {
            '+' => {
                index += 1;
                Token::Plus
            }
            '-' => {
                index += 1;
                Token::Minus
            }
            '*' => {
                index += 1;
                Token::Star
            }
            '/' => {
                index += 1;
                Token::Slash
            }
            '^' => {
                index += 1;
                Token::Caret
            }
            '(' => {
                index += 1;
                Token::LParen
            }
            ')' => {
                index += 1;
                Token::RParen
            }
            ',' => {
                index += 1;
                Token::Comma
            }
            '>' => {
                index += 1;
                if index < chars.len() && chars[index] == '=' {
                    index += 1;
                    Token::Ge
                } else {
                    Token::Gt
                }
            }
            '<' => {
                index += 1;
                if index < chars.len() && chars[index] == '=' {
                    index += 1;
                    Token::Le
                } else {
                    Token::Lt
                }
            }
            '=' => {
                index += 1;
                Token::Equal
            }
            '.' | '0'..='9' => parse_number(&chars, &mut index)?,
            letter if letter.is_ascii_alphabetic() => {
                let start = index;
                index += 1;
                while index < chars.len() && chars[index].is_ascii_alphanumeric() {
                    index += 1;
                }
                let name: String = chars[start..index].iter().collect();
                Token::Ident(name)
            }
            other => {
                return Err(GraphError::Parse(format!(
                    "unexpected character '{other}' at position {index}"
                )));
            }
        };
        tokens.push(token);
    }
    Ok(tokens)
}

fn parse_number(chars: &[char], index: &mut usize) -> Result<Token, GraphError> {
    let start = *index;
    let mut saw_digit = false;
    while *index < chars.len() && chars[*index].is_ascii_digit() {
        *index += 1;
        saw_digit = true;
    }
    if *index < chars.len() && chars[*index] == '.' {
        *index += 1;
        while *index < chars.len() && chars[*index].is_ascii_digit() {
            *index += 1;
            saw_digit = true;
        }
    }
    if !saw_digit {
        return Err(GraphError::Parse("invalid number '.'".to_string()));
    }
    if *index < chars.len() && (chars[*index] == 'e' || chars[*index] == 'E') {
        let mut exponent = *index + 1;
        if exponent < chars.len() && (chars[exponent] == '+' || chars[exponent] == '-') {
            exponent += 1;
        }
        let digits_start = exponent;
        while exponent < chars.len() && chars[exponent].is_ascii_digit() {
            exponent += 1;
        }
        if exponent > digits_start {
            *index = exponent;
        }
    }
    let text: String = chars[start..*index].iter().collect();
    let value: f64 = text
        .parse()
        .map_err(|_| GraphError::Parse(format!("invalid number '{text}'")))?;
    if !value.is_finite() {
        return Err(GraphError::Parse(format!("number out of range '{text}'")));
    }
    Ok(Token::Number(value))
}

fn describe(token: &Token) -> String {
    match token {
        Token::Number(value) => format!("number {value}"),
        Token::Ident(name) => format!("identifier '{name}'"),
        Token::Plus => "'+'".to_string(),
        Token::Minus => "'-'".to_string(),
        Token::Star => "'*'".to_string(),
        Token::Slash => "'/'".to_string(),
        Token::Caret => "'^'".to_string(),
        Token::LParen => "'('".to_string(),
        Token::RParen => "')'".to_string(),
        Token::Comma => "','".to_string(),
        Token::Ge => "'>='".to_string(),
        Token::Le => "'<='".to_string(),
        Token::Gt => "'>'".to_string(),
        Token::Lt => "'<'".to_string(),
        Token::Equal => "'='".to_string(),
    }
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.pos).cloned();
        if token.is_some() {
            self.pos += 1;
        }
        token
    }

    fn parse_equality(&mut self) -> Result<Expr, GraphError> {
        let left = self.parse_comparison()?;
        if matches!(self.peek(), Some(Token::Equal)) {
            self.pos += 1;
            let right = self.parse_comparison()?;
            if matches!(self.peek(), Some(Token::Equal)) {
                return Err(GraphError::Parse(
                    "an equation may contain only one '='".to_string(),
                ));
            }
            Ok(Expr::Equal(Box::new(left), Box::new(right)))
        } else {
            Ok(left)
        }
    }

    fn parse_comparison(&mut self) -> Result<Expr, GraphError> {
        let left = self.parse_expr()?;
        let op = match self.peek() {
            Some(Token::Ge) => Some(CompareOp::Ge),
            Some(Token::Le) => Some(CompareOp::Le),
            Some(Token::Gt) => Some(CompareOp::Gt),
            Some(Token::Lt) => Some(CompareOp::Lt),
            _ => None,
        };
        if let Some(op) = op {
            self.pos += 1;
            let right = self.parse_expr()?;
            Ok(Expr::Compare(op, Box::new(left), Box::new(right)))
        } else {
            Ok(left)
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, GraphError> {
        let mut left = self.parse_term()?;
        loop {
            let op = match self.peek() {
                Some(Token::Plus) => BinaryOp::Add,
                Some(Token::Minus) => BinaryOp::Sub,
                _ => break,
            };
            self.pos += 1;
            let right = self.parse_term()?;
            left = Expr::Binary(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Expr, GraphError> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.peek() {
                Some(Token::Star) => {
                    self.pos += 1;
                    BinaryOp::Mul
                }
                Some(Token::Slash) => {
                    self.pos += 1;
                    BinaryOp::Div
                }
                Some(Token::Number(_) | Token::Ident(_) | Token::LParen) => {
                    let right = self.parse_power()?;
                    left = Expr::Binary(BinaryOp::Mul, Box::new(left), Box::new(right));
                    continue;
                }
                _ => break,
            };
            let right = self.parse_unary()?;
            left = Expr::Binary(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, GraphError> {
        match self.peek() {
            Some(Token::Plus) => {
                self.pos += 1;
                self.parse_unary()
            }
            Some(Token::Minus) => {
                self.pos += 1;
                let inner = self.parse_unary()?;
                Ok(Expr::Neg(Box::new(inner)))
            }
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<Expr, GraphError> {
        let base = self.parse_primary()?;
        if matches!(self.peek(), Some(Token::Caret)) {
            self.pos += 1;
            let exponent = self.parse_unary()?;
            Ok(Expr::Binary(
                BinaryOp::Pow,
                Box::new(base),
                Box::new(exponent),
            ))
        } else {
            Ok(base)
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, GraphError> {
        match self.next() {
            Some(Token::Number(value)) => Ok(Expr::Number(value)),
            Some(Token::LParen) => {
                let expression = self.parse_equality()?;
                match self.next() {
                    Some(Token::RParen) => Ok(expression),
                    Some(token) => Err(GraphError::Parse(format!(
                        "unexpected {}; expected ')'",
                        describe(&token)
                    ))),
                    None => Err(GraphError::Parse("missing closing parenthesis".to_string())),
                }
            }
            Some(Token::Ident(name)) => self.parse_identifier(name),
            Some(token) => Err(GraphError::Parse(format!(
                "unexpected {}; expected a value",
                describe(&token)
            ))),
            None => Err(GraphError::Parse(
                "unexpected end of expression; expected a value".to_string(),
            )),
        }
    }

    fn parse_identifier(&mut self, name: String) -> Result<Expr, GraphError> {
        if let Some(function) = Function::from_name(&name) {
            if !matches!(self.peek(), Some(Token::LParen)) {
                return Err(GraphError::Parse(format!(
                    "function '{name}' must be followed by '('"
                )));
            }
            self.pos += 1;
            let mut args = Vec::new();
            if !matches!(self.peek(), Some(Token::RParen)) {
                args.push(self.parse_expr()?);
                while matches!(self.peek(), Some(Token::Comma)) {
                    self.pos += 1;
                    args.push(self.parse_expr()?);
                }
            }
            match self.next() {
                Some(Token::RParen) => {}
                Some(token) => {
                    return Err(GraphError::Parse(format!(
                        "unexpected {}; expected ')' after arguments to '{name}'",
                        describe(&token)
                    )));
                }
                None => {
                    return Err(GraphError::Parse(format!(
                        "missing ')' after arguments to '{name}'"
                    )));
                }
            }
            function.validate_arity(&name, args.len())?;
            Ok(Expr::Call(function, args))
        } else if name == "x" {
            Ok(Expr::Variable)
        } else if name == "y" {
            Ok(Expr::VariableY)
        } else if name == "pi" {
            Ok(Expr::Number(std::f64::consts::PI))
        } else if name == "e" {
            Ok(Expr::Number(std::f64::consts::E))
        } else {
            Err(GraphError::Parse(format!("unknown identifier '{name}'")))
        }
    }
}
