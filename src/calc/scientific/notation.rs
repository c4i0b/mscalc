use rust_decimal::Decimal;

use super::super::format::FormatOptions;

pub(super) fn format_scientific(value: Decimal, options: FormatOptions) -> String {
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
    let digits = String::from_utf8(digits).expect("decimal digits are ASCII");
    let mut result = String::new();
    if negative {
        result.push('-');
    }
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
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;
    use std::str::FromStr;

    fn options() -> FormatOptions {
        FormatOptions {
            grouping: false,
            ..FormatOptions::default()
        }
    }

    fn format(value: &str) -> String {
        format_scientific(Decimal::from_str(value).unwrap(), options())
    }

    #[test]
    fn formats_nonzero_values_with_signed_exponent() {
        assert_eq!(format("1234"), "1.234e+3");
        assert_eq!(format("1234500"), "1.2345e+6");
        assert_eq!(format("-1234"), "-1.234e+3");
        assert_eq!(format("0.00123"), "1.23e-3");
        assert_eq!(format("5"), "5e+0");
        assert_eq!(format("0"), "0");
    }

    #[test]
    fn honors_rounding_separator_and_significant_digit_limit() {
        let three = FormatOptions {
            max_significant_digits: 3,
            ..options()
        };
        assert_eq!(
            format_scientific(Decimal::from_str("1235000").unwrap(), three),
            "1.24e+6"
        );
        assert_eq!(
            format_scientific(Decimal::from_str("9995000").unwrap(), three),
            "1e+7"
        );
        let custom = FormatOptions {
            decimal_separator: ',',
            group_separator: '.',
            ..options()
        };
        assert_eq!(
            format_scientific(Decimal::from_str("1234.5").unwrap(), custom),
            "1,2345e+3"
        );
    }
}
