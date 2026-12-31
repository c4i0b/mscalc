use rust_decimal::Decimal;

const MAX_ZEROS_AFTER_DECIMAL: i32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatOptions {
    pub grouping: bool,
    pub max_significant_digits: usize,
    pub decimal_separator: char,
    pub group_separator: char,
}

impl Default for FormatOptions {
    fn default() -> Self {
        Self {
            grouping: true,
            max_significant_digits: 16,
            decimal_separator: '.',
            group_separator: ',',
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NumberFormat {
    #[default]
    System,
    Period,
    Comma,
}

impl NumberFormat {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "system" => Ok(Self::System),
            "period" => Ok(Self::Period),
            "comma" => Ok(Self::Comma),
            other => Err(format!(
                "invalid number format '{other}': expected system, period or comma"
            )),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Period => "period",
            Self::Comma => "comma",
        }
    }
}

pub fn format_decimal(value: Decimal, options: FormatOptions) -> String {
    if value.is_zero() {
        return "0".to_string();
    }

    let max_digits = options.max_significant_digits.max(1);
    let negative = value.is_sign_negative();
    let magnitude = value.abs();
    let mut digits = magnitude.mantissa().unsigned_abs().to_string().into_bytes();
    let mut exponent = digits.len() as i32 - 1 - magnitude.scale() as i32;

    if digits.len() > max_digits {
        let next = digits[max_digits] - b'0';
        digits.truncate(max_digits);
        if next >= 5 {
            let mut carry = true;
            for digit in digits.iter_mut().rev() {
                if *digit == b'9' {
                    *digit = b'0';
                } else {
                    *digit += 1;
                    carry = false;
                    break;
                }
            }
            if carry {
                digits.clear();
                digits.push(b'1');
                digits.resize(max_digits, b'0');
                exponent += 1;
            }
        }
    }

    while digits.len() > 1 && digits.last() == Some(&b'0') {
        digits.pop();
    }

    let integer_places = exponent + 1;
    let small_scientific = integer_places < -MAX_ZEROS_AFTER_DECIMAL
        && digits.len() as i32 - integer_places > max_digits as i32;
    let scientific = (exponent >= 0 && exponent as usize >= max_digits) || small_scientific;

    let digits = String::from_utf8(digits).expect("decimal digits are ASCII");
    let mut result = String::new();
    if negative {
        result.push('-');
    }

    if scientific {
        result.push(digits.as_bytes()[0] as char);
        if digits.len() > 1 {
            result.push(options.decimal_separator);
            result.push_str(&digits[1..]);
        }
        result.push('e');
        if exponent >= 0 {
            result.push('+');
        } else {
            result.push('-');
        }
        result.push_str(&exponent.unsigned_abs().to_string());
        return result;
    }

    let (integer, fraction) = if exponent < 0 {
        let mut fraction = String::new();
        for _ in 0..(-exponent - 1) {
            fraction.push('0');
        }
        fraction.push_str(&digits);
        ("0".to_string(), fraction)
    } else {
        let integer_len = (exponent + 1) as usize;
        if digits.len() <= integer_len {
            let mut integer = digits;
            while integer.len() < integer_len {
                integer.push('0');
            }
            (integer, String::new())
        } else {
            (
                digits[..integer_len].to_string(),
                digits[integer_len..].to_string(),
            )
        }
    };

    if options.grouping {
        result.push_str(&insert_grouping(&integer, options.group_separator));
    } else {
        result.push_str(&integer);
    }
    if !fraction.is_empty() {
        result.push(options.decimal_separator);
        result.push_str(&fraction);
    }
    result
}

fn insert_grouping(integer: &str, separator: char) -> String {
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
    use super::*;
    use rust_decimal::Decimal;
    use std::str::FromStr;

    fn format(value: &str) -> String {
        format_decimal(Decimal::from_str(value).unwrap(), FormatOptions::default())
    }

    fn format_with(value: &str, options: FormatOptions) -> String {
        format_decimal(Decimal::from_str(value).unwrap(), options)
    }

    #[test]
    fn zero_and_negative_zero_render_plain_zero() {
        assert_eq!(format_decimal(Decimal::ZERO, FormatOptions::default()), "0");
        let negative_zero = Decimal::from_str("-0").unwrap();
        assert_eq!(format_decimal(negative_zero, FormatOptions::default()), "0");
        assert_eq!(
            format_decimal(-Decimal::ZERO, FormatOptions::default()),
            "0"
        );
    }

    #[test]
    fn formats_integers_with_grouping() {
        assert_eq!(format("0"), "0");
        assert_eq!(format("7"), "7");
        assert_eq!(format("123"), "123");
        assert_eq!(format("1234"), "1,234");
        assert_eq!(format("1000000"), "1,000,000");
    }

    #[test]
    fn grouping_can_be_disabled() {
        let options = FormatOptions {
            grouping: false,
            ..FormatOptions::default()
        };
        assert_eq!(format_with("1234567", options), "1234567");
        assert_eq!(format_with("1234567.89", options), "1234567.89");
    }

    #[test]
    fn formats_decimals() {
        assert_eq!(format("0.5"), "0.5");
        assert_eq!(format("123.456"), "123.456");
        assert_eq!(format("1234.5678"), "1,234.5678");
    }

    #[test]
    fn strips_trailing_fractional_zeros_and_dangling_separator() {
        assert_eq!(format("12.3400"), "12.34");
        assert_eq!(format("1.2300"), "1.23");
        assert_eq!(format("5.000"), "5");
        assert_eq!(format("100.00"), "100");
    }

    #[test]
    fn pads_integer_trailing_zeros() {
        assert_eq!(format("1200"), "1,200");
        assert_eq!(format("100000"), "100,000");
    }

    #[test]
    fn rounds_midpoint_away_from_zero() {
        let two_digits = FormatOptions {
            max_significant_digits: 2,
            ..FormatOptions::default()
        };
        assert_eq!(format_with("1.25", two_digits), "1.3");
        assert_eq!(format_with("-1.25", two_digits), "-1.3");
        assert_eq!(format_with("1.24", two_digits), "1.2");
        assert_eq!(format_with("0.125", two_digits), "0.13");

        let one_digit = FormatOptions {
            max_significant_digits: 1,
            ..FormatOptions::default()
        };
        assert_eq!(format_with("2.5", one_digit), "3");
        assert_eq!(format_with("-2.5", one_digit), "-3");
        assert_eq!(format_with("2.49", one_digit), "2");
    }

    #[test]
    fn rounding_strips_trailing_zeros_and_handles_carry() {
        let three_digits = FormatOptions {
            max_significant_digits: 3,
            ..FormatOptions::default()
        };
        assert_eq!(format_with("1.999", three_digits), "2");
    }

    #[test]
    fn rounding_carry_across_scientific_threshold_switches_notation() {
        let three_digits = FormatOptions {
            max_significant_digits: 3,
            ..FormatOptions::default()
        };
        assert_eq!(format_with("999.5", three_digits), "1e+3");
        assert_eq!(format("9999999999999999.5"), "1e+16");
        assert_eq!(format("-9999999999999999.5"), "-1e+16");
        assert_eq!(format("9999999999999999.4"), "9,999,999,999,999,999");
    }

    #[test]
    fn custom_separators_are_honored() {
        let options = FormatOptions {
            grouping: true,
            max_significant_digits: 16,
            decimal_separator: ',',
            group_separator: '.',
        };
        assert_eq!(format_with("1234567.89", options), "1.234.567,89");
        assert_eq!(format_with("1234", options), "1.234");
    }

    #[test]
    fn negative_values_keep_sign() {
        assert_eq!(format("-1234.5"), "-1,234.5");
        assert_eq!(format("-0.125"), "-0.125");
    }

    #[test]
    fn scientific_notation_starts_at_boundary() {
        assert_eq!(format("9999999999999999"), "9,999,999,999,999,999");
        assert_eq!(format("10000000000000000"), "1e+16");
        assert_eq!(format("-10000000000000000"), "-1e+16");
        assert_eq!(format("123456789012345600000"), "1.234567890123456e+20");
        assert_eq!(
            format_with("10000000000000000", FormatOptions::default()),
            "1e+16"
        );
    }

    #[test]
    fn scientific_mantissa_rounds_and_strips_zeros() {
        let three_digits = FormatOptions {
            max_significant_digits: 3,
            ..FormatOptions::default()
        };
        assert_eq!(format_with("1235000", three_digits), "1.24e+6");
        assert_eq!(format_with("9995000", three_digits), "1e+7");
    }

    #[test]
    fn formats_one_third_style_values() {
        assert_eq!(
            format("0.3333333333333333333333333333"),
            "0.3333333333333333"
        );
        assert_eq!(
            format("0.6666666666666666666666666667"),
            "0.6666666666666667"
        );
        assert_eq!(format("0.0001234567890123456789"), "1.234567890123457e-4");
    }

    #[test]
    fn small_numbers_use_scientific_after_two_zeros_when_digits_overflow() {
        assert_eq!(format("0.000123"), "0.000123");
        assert_eq!(format("0.0001234"), "0.0001234");
        assert_eq!(format("0.001234567890123456"), "0.001234567890123456");
        assert_eq!(format("0.0001234567890123456"), "1.234567890123456e-4");
        assert_eq!(format("-0.0001234567890123456"), "-1.234567890123456e-4");
        assert_eq!(format("0.0000000000000001"), "0.0000000000000001");
        assert_eq!(format("0.0000000000000001234"), "1.234e-16");
    }
    #[test]
    fn number_format_parses_and_renders_all_values() {
        for (text, choice) in [
            ("system", NumberFormat::System),
            ("period", NumberFormat::Period),
            ("comma", NumberFormat::Comma),
        ] {
            assert_eq!(NumberFormat::parse(text), Ok(choice));
            assert_eq!(choice.as_str(), text);
        }
        let error = NumberFormat::parse("space").unwrap_err();
        assert!(error.contains("space") && error.contains("period"));
        assert!(NumberFormat::parse("Period").is_err());
        assert_eq!(NumberFormat::default(), NumberFormat::System);
    }
}
