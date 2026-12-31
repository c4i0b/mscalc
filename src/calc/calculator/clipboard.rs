use rust_decimal::Decimal;

use super::super::format::{FormatOptions, format_decimal};
use super::entry::{format_entry, significant_digits};
use super::{CalcError, Calculator};

impl Calculator {
    pub fn copy_text(&self) -> String {
        if let Some(error) = self.error {
            return error.message().to_string();
        }
        let ungrouped = FormatOptions {
            grouping: false,
            ..self.format
        };
        if self.typing {
            format_entry(&self.entry, ungrouped)
        } else {
            format_decimal(self.current, ungrouped)
        }
    }

    pub fn paste(&mut self, text: &str) {
        let Some(value) = Self::parse_pasted(text, self.format) else {
            self.set_error(CalcError::InvalidInput);
            return;
        };
        if self.error.is_some() {
            self.reset();
        }
        self.start_entry_with_value(value);
    }

    fn parse_pasted(text: &str, options: FormatOptions) -> Option<Decimal> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return None;
        }
        let (negative, body) = match trimmed.as_bytes()[0] {
            b'+' => (false, &trimmed[1..]),
            b'-' => (true, &trimmed[1..]),
            _ => (false, trimmed),
        };
        if body.is_empty() {
            return None;
        }
        let (mantissa, exponent) = match body.find(['e', 'E']) {
            Some(index) => {
                let exponent = &body[index + 1..];
                if !valid_exponent(exponent) {
                    return None;
                }
                (&body[..index], Some(exponent))
            }
            None => (body, None),
        };
        if mantissa.is_empty() {
            return None;
        }
        let decimal_separator = options.decimal_separator;
        let group_separator = options.group_separator;
        let mut dot = false;
        let mut digits = String::new();
        let mut canonical = String::new();
        for ch in mantissa.chars() {
            match ch {
                '0'..='9' => {
                    digits.push(ch);
                    canonical.push(ch);
                }
                c if c == decimal_separator && !dot => {
                    dot = true;
                    canonical.push('.');
                }
                c if c == group_separator && group_separator != decimal_separator => {}
                _ => return None,
            }
        }
        if digits.is_empty() || significant_digits(&digits) > options.max_significant_digits.max(1)
        {
            return None;
        }
        let canonical = match canonical.split_once('.') {
            Some((integer, "")) => integer.to_string(),
            Some(("", fraction)) => format!("0.{fraction}"),
            Some((integer, fraction)) => format!("{integer}.{fraction}"),
            None => canonical,
        };
        let signed = if negative {
            format!("-{canonical}")
        } else {
            canonical
        };
        let text = match exponent {
            Some(exponent) => format!("{signed}e{exponent}"),
            None => signed,
        };
        text.parse::<Decimal>().ok()
    }
}

fn valid_exponent(exponent: &str) -> bool {
    let digits = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
    !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::super::super::format::FormatOptions;
    use super::super::{Action, CalcError, Calculator};

    #[test]
    fn paste_honors_configured_decimal_separator_and_copy_is_ungrouped() {
        let mut calculator = Calculator::with_format(FormatOptions {
            grouping: true,
            decimal_separator: ',',
            group_separator: '.',
            ..FormatOptions::default()
        });
        calculator.paste("  -1,5 ");
        assert_eq!(calculator.display(), "-1,5");
        assert_eq!(calculator.copy_text(), "-1,5");
        calculator.paste("1234,5");
        assert_eq!(calculator.display(), "1.234,5");
        assert_eq!(calculator.copy_text(), "1234,5");
    }

    #[test]
    fn paste_edges_and_invalid_input_sets_error_and_recovers() {
        let mut calculator = Calculator::new();
        calculator.paste("-0.0");
        assert_eq!(calculator.display(), "0");
        calculator.paste("0.0000000000000001");
        assert_eq!(calculator.display(), "0.0000000000000001");

        calculator.handle(Action::Clear);
        calculator.handle(Action::Digit(7));
        calculator.handle(Action::Add);
        calculator.paste("bad");
        assert_eq!(calculator.error(), Some(CalcError::InvalidInput));
        assert_eq!(calculator.display(), "Invalid input");
        calculator.paste("8");
        assert_eq!(calculator.error(), None);
        assert_eq!(calculator.display(), "8");
        calculator.handle(Action::Equals);
        assert_eq!(calculator.display(), "8");

        calculator.handle(Action::Clear);
        for action in [
            Action::Digit(2),
            Action::Add,
            Action::Digit(3),
            Action::Equals,
        ] {
            calculator.handle(action);
        }
        calculator.paste("1e5");
        assert_eq!(calculator.error(), None);
        assert_eq!(calculator.display(), "100,000");
        calculator.handle(Action::Clear);
        calculator.paste("1,234.5");
        assert_eq!(calculator.display(), "1,234.5");
        calculator.handle(Action::Clear);
        calculator.paste("bad");
        assert_eq!(calculator.error(), Some(CalcError::InvalidInput));
        assert_eq!(calculator.history().len(), 1);
        calculator.handle(Action::Digit(4));
        assert_eq!(calculator.error(), Some(CalcError::InvalidInput));
        calculator.handle(Action::Clear);
        calculator.handle(Action::Digit(4));
        assert_eq!(calculator.display(), "4");
        assert_eq!(calculator.error(), None);
    }

    #[test]
    fn paste_groups_follow_the_configured_separators() {
        let mut calculator = Calculator::with_format(FormatOptions {
            grouping: true,
            decimal_separator: ',',
            group_separator: '.',
            ..FormatOptions::default()
        });
        calculator.paste("1.234,5");
        assert_eq!(calculator.display(), "1.234,5");
        assert_eq!(calculator.copy_text(), "1234,5");
        calculator.handle(Action::Clear);
        calculator.paste("1,25e2");
        assert_eq!(calculator.display(), "125");
    }
}
