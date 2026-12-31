use rust_decimal::Decimal;

use super::super::format::FormatOptions;
use super::Calculator;

impl Calculator {
    pub(super) fn input_digit(&mut self, digit: u8) {
        if digit > 9 {
            return;
        }
        if !self.typing {
            self.begin_entry();
        }
        if self.pending.is_some() {
            self.awaiting_operand = false;
        }
        if self.entry == "0" || self.entry == "-0" {
            self.entry = if digit == 0 {
                "0".to_string()
            } else if self.entry.starts_with('-') {
                format!("-{digit}")
            } else {
                digit.to_string()
            };
            return;
        }
        let candidate = format!("{}{}", self.entry, digit);
        if significant_digits(&candidate) <= 16 {
            self.entry = candidate;
        }
    }

    pub(super) fn input_decimal(&mut self) {
        if !self.typing {
            self.begin_entry();
            self.entry.push('.');
        } else if !self.entry.contains('.') {
            self.entry.push('.');
        }
        if self.pending.is_some() {
            self.awaiting_operand = false;
        }
    }

    pub(super) fn backspace(&mut self) {
        if !self.typing {
            return;
        }
        if self.entry.len() <= 1 {
            self.entry = "0".to_string();
            return;
        }
        self.entry.pop();
        if self.entry == "-" || self.entry == "-0" || self.entry.is_empty() {
            self.entry = "0".to_string();
        }
    }

    pub(super) fn clear_entry(&mut self) {
        if self.error.is_some() {
            self.reset();
            return;
        }
        self.reset_entry();
    }

    pub(super) fn toggle_sign(&mut self) {
        if self.typing {
            if self.entry.starts_with('-') {
                self.entry.remove(0);
            } else if Self::parse_entry(&self.entry) != Decimal::ZERO {
                self.entry.insert(0, '-');
            }
        } else if !self.current.is_zero() {
            let toggled = -self.current;
            self.current = toggled;
            if self.awaiting_operand
                && let Some((op, _)) = self.pending
            {
                self.pending = Some((op, toggled));
                self.expression = format!("{} {} ", self.format_value(toggled), op.symbol());
            }
        }
    }

    pub(super) fn parse_entry(entry: &str) -> Decimal {
        let text = entry.trim_end_matches('.');
        text.parse().unwrap_or(Decimal::ZERO)
    }

    pub(super) fn start_entry_with_value(&mut self, value: Decimal) {
        self.begin_entry();
        self.entry = entry_from_decimal(value);
        self.current = value;
    }

    pub(super) fn recall_value(&mut self, value: Decimal) {
        if self.pending.is_none() {
            self.expression.clear();
        }
        self.finish_result(value);
    }
}

pub(super) fn significant_digits(text: &str) -> usize {
    let digits: String = text.chars().filter(|c| c.is_ascii_digit()).collect();
    digits.trim_start_matches('0').len()
}

pub(super) fn entry_from_decimal(value: Decimal) -> String {
    if value.is_zero() {
        "0".to_string()
    } else {
        value.normalize().to_string()
    }
}

pub(super) fn format_entry(entry: &str, options: FormatOptions) -> String {
    let (negative, rest) = match entry.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, entry),
    };
    let (integer, fraction) = match rest.split_once('.') {
        Some((integer, fraction)) => (integer, Some(fraction)),
        None => (rest, None),
    };
    let mut result = String::with_capacity(entry.len() + entry.len() / 3);
    if negative {
        result.push('-');
    }
    if options.grouping {
        result.push_str(&group_integer(integer, options.group_separator));
    } else {
        result.push_str(integer);
    }
    if let Some(fraction) = fraction {
        result.push(options.decimal_separator);
        result.push_str(fraction);
    }
    result
}

fn group_integer(integer: &str, separator: char) -> String {
    let len = integer.len();
    if len <= 3 {
        return integer.to_string();
    }
    let mut grouped = String::with_capacity(len + len / 3);
    for (index, byte) in integer.bytes().enumerate() {
        if index > 0 && (len - index) % 3 == 0 {
            grouped.push(separator);
        }
        grouped.push(byte as char);
    }
    grouped
}

#[cfg(test)]
mod tests {
    use super::super::super::format::FormatOptions;
    use super::super::{Action, Action::*};
    use super::*;

    fn calc() -> Calculator {
        Calculator::with_format(FormatOptions {
            grouping: false,
            ..FormatOptions::default()
        })
    }

    fn run(actions: &[Action]) -> Calculator {
        actions.iter().fold(calc(), |mut c, &action| {
            c.handle(action);
            c
        })
    }

    fn then(mut calculator: Calculator, actions: &[Action]) -> Calculator {
        for &action in actions {
            calculator.handle(action);
        }
        calculator
    }

    #[test]
    fn entry_editing_and_clear() {
        let calculator = Calculator::default();
        assert_eq!(calculator.display(), "0");
        assert_eq!(calculator.expression(), "");
        assert_eq!(calculator.error(), None);
        assert_eq!(run(&[Digit(0), Digit(5)]).display(), "5");
        let text = "12345678901234567";
        let actions: Vec<Action> = text.bytes().map(|b| Digit(b - b'0')).collect();
        assert_eq!(run(&actions).display(), "1234567890123456");
        let mut actions = vec![Digit(0), Decimal];
        actions.extend("1234567890123456".bytes().map(|b| Digit(b - b'0')));
        actions.push(Digit(9));
        assert_eq!(run(&actions).display(), "0.1234567890123456");
        let mut fractional_zeros = vec![Digit(0), Decimal];
        fractional_zeros.extend(
            "00000000000000012345678901234567"
                .bytes()
                .map(|b| Digit(b - b'0')),
        );
        assert_eq!(
            run(&fractional_zeros).display(),
            "0.0000000000000001234567890123456"
        );
        assert_eq!(run(&[Decimal]).display(), "0.");
        assert_eq!(run(&[Decimal, Digit(5), Decimal]).display(), "0.5");
        assert_eq!(run(&[Digit(1), Digit(2), Backspace]).display(), "1");
        assert_eq!(run(&[Digit(1), Backspace, Backspace]).display(), "0");
        assert_eq!(run(&[Digit(7), Equals, Backspace]).display(), "7");
        assert_eq!(run(&[Digit(9), SquareRoot, Backspace]).display(), "3");
        let calculator = run(&[Digit(1), Digit(2), Add, Digit(3), ClearEntry]);
        assert_eq!(calculator.display(), "0");
        assert_eq!(calculator.expression(), "12 + ");
        assert_eq!(then(calculator, &[Digit(4), Equals]).display(), "16");
        let calculator = run(&[Digit(1), Digit(2), Add, Digit(3), Clear]);
        assert_eq!(calculator.display(), "0");
        assert_eq!(calculator.expression(), "");
        assert_eq!(then(calculator, &[Digit(4), Equals]).display(), "4");
        assert_eq!(run(&[Digit(5), ToggleSign]).display(), "-5");
        assert_eq!(run(&[Digit(5), ToggleSign, ToggleSign]).display(), "5");
        assert_eq!(run(&[Digit(0), ToggleSign]).display(), "0");
        assert_eq!(run(&[Decimal, Digit(5), ToggleSign]).display(), "-0.5");
        let calculator = run(&[Digit(2), Add, Digit(3), Equals, ToggleSign]);
        assert_eq!(calculator.display(), "-5");
    }

    #[test]
    fn format_entry_honors_decimal_separator_without_grouping() {
        let options = FormatOptions {
            grouping: false,
            decimal_separator: ',',
            group_separator: '.',
            ..FormatOptions::default()
        };
        assert_eq!(format_entry("1234.5", options), "1234,5");
        assert_eq!(format_entry("-1234.", options), "-1234,");
        assert_eq!(format_entry("0.", options), "0,");
        let grouped = FormatOptions {
            grouping: true,
            decimal_separator: ',',
            group_separator: '.',
            ..FormatOptions::default()
        };
        assert_eq!(format_entry("-1234.50", grouped), "-1.234,50");
        assert_eq!(format_entry("0.", FormatOptions::default()), "0.");
    }
}
