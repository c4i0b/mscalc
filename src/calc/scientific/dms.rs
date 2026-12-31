use std::fmt;
use std::str::FromStr;

use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;

use super::super::format::{FormatOptions, format_decimal};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DmsError {
    Empty,
    InvalidSyntax,
    OutOfRange,
}

impl fmt::Display for DmsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "empty degrees-minutes-seconds input",
            Self::InvalidSyntax => "invalid degrees-minutes-seconds syntax",
            Self::OutOfRange => "minutes and seconds must be below 60",
        })
    }
}

/// Degrees-minutes-seconds value. The sign applies to the whole angle, and
/// the decimal degrees value is what arithmetic and trig consume.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dms {
    negative: bool,
    degrees: Decimal,
    minutes: u32,
    seconds: Decimal,
}

impl Dms {
    pub fn from_decimal(degrees: Decimal) -> Self {
        let negative = degrees.is_sign_negative() && !degrees.is_zero();
        let total = degrees.abs();
        let whole_degrees = total.trunc();
        let minutes_total = (total - whole_degrees) * Decimal::from(60);
        let minutes = minutes_total.trunc().to_u32().unwrap_or(0);
        let seconds = (minutes_total - Decimal::from(minutes)) * Decimal::from(60);
        Self {
            negative,
            degrees: whole_degrees,
            minutes,
            seconds,
        }
    }

    /// Parses either canonical `D°M'S"` notation (with optional minute/second
    /// parts) or decimal degrees such as `45.5`.
    pub fn parse(text: &str) -> Result<Self, DmsError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(DmsError::Empty);
        }
        if !text.contains('°') && !text.contains('\'') && !text.contains('"') {
            return Decimal::from_str(text)
                .map(Self::from_decimal)
                .map_err(|_| DmsError::InvalidSyntax);
        }
        let (negative, rest) = split_sign(text);
        let (degree_text, after_degree) = rest.split_once('°').ok_or(DmsError::InvalidSyntax)?;
        if degree_text.is_empty() || !degree_text.bytes().all(|b| b.is_ascii_digit()) {
            return Err(DmsError::InvalidSyntax);
        }
        let degrees = Decimal::from_str(degree_text).map_err(|_| DmsError::InvalidSyntax)?;
        let (mut minutes, mut seconds) = (0, Decimal::ZERO);
        if !after_degree.is_empty() {
            let (minute_text, after_minute) = after_degree
                .split_once('\'')
                .ok_or(DmsError::InvalidSyntax)?;
            if minute_text.is_empty() || !minute_text.bytes().all(|b| b.is_ascii_digit()) {
                return Err(DmsError::InvalidSyntax);
            }
            minutes = minute_text
                .parse::<u32>()
                .map_err(|_| DmsError::OutOfRange)?;
            if !after_minute.is_empty() {
                let second_text = after_minute
                    .strip_suffix('"')
                    .ok_or(DmsError::InvalidSyntax)?;
                if !second_text.is_empty() {
                    if !second_text.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
                        return Err(DmsError::InvalidSyntax);
                    }
                    seconds =
                        Decimal::from_str(second_text).map_err(|_| DmsError::InvalidSyntax)?;
                }
            }
        }
        Self::validated(negative, degrees, minutes, seconds)
    }

    /// Parses the Scientific entry form where `.` separates D, M and S:
    /// `45.30.15` is 45°30'15". Canonical D°M'S" text is accepted as well.
    pub fn parse_entry(text: &str) -> Result<Self, DmsError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(DmsError::Empty);
        }
        if text.contains('°') || text.contains('\'') || text.contains('"') {
            return Self::parse(text);
        }
        let (negative, rest) = split_sign(text);
        let parts: Vec<&str> = rest.split('.').collect();
        if parts.is_empty() || parts.len() > 3 || parts[0].is_empty() {
            return Err(DmsError::InvalidSyntax);
        }
        if !parts
            .iter()
            .all(|part| part.bytes().all(|b| b.is_ascii_digit()))
        {
            return Err(DmsError::InvalidSyntax);
        }
        let minutes = match parts.get(1).copied() {
            None => 0,
            Some("") if parts.len() == 2 => 0,
            Some("") => return Err(DmsError::InvalidSyntax),
            Some(value) => value.parse::<u32>().map_err(|_| DmsError::OutOfRange)?,
        };
        let seconds = match parts.get(2).copied() {
            None | Some("") => Decimal::ZERO,
            Some(value) => Decimal::from_str(value).map_err(|_| DmsError::InvalidSyntax)?,
        };
        let degrees = Decimal::from_str(parts[0]).map_err(|_| DmsError::InvalidSyntax)?;
        Self::validated(negative, degrees, minutes, seconds)
    }

    fn validated(
        negative: bool,
        degrees: Decimal,
        minutes: u32,
        seconds: Decimal,
    ) -> Result<Self, DmsError> {
        if minutes >= 60 || seconds >= Decimal::from(60) || seconds.is_sign_negative() {
            return Err(DmsError::OutOfRange);
        }
        let zero = degrees.is_zero() && minutes == 0 && seconds.is_zero();
        Ok(Self {
            negative: negative && !zero,
            degrees,
            minutes,
            seconds,
        })
    }

    pub fn to_decimal_degrees(&self) -> Decimal {
        let mut value = self.degrees;
        value += Decimal::from(self.minutes) / Decimal::from(60);
        value += self.seconds / Decimal::from(3600);
        if self.negative { -value } else { value }
    }

    pub fn format(&self, options: FormatOptions) -> String {
        let ungrouped = FormatOptions {
            grouping: false,
            ..options
        };
        let mut degrees = self.degrees;
        let mut minutes = self.minutes;
        let mut seconds = self.seconds;
        let seconds_text = format_decimal(seconds, ungrouped);
        if seconds_text
            .parse::<Decimal>()
            .is_ok_and(|value| value >= Decimal::from(60))
        {
            seconds = Decimal::ZERO;
            minutes += 1;
            if minutes >= 60 {
                minutes -= 60;
                degrees += Decimal::ONE;
            }
        }
        let degrees = format_decimal(degrees, ungrouped);
        let seconds = format_decimal(seconds, ungrouped);
        let sign = if self.negative { "-" } else { "" };
        format!("{sign}{degrees}°{minutes}'{seconds}\"")
    }

    pub fn negative(&self) -> bool {
        self.negative
    }

    pub fn degrees(&self) -> Decimal {
        self.degrees
    }

    pub fn minutes(&self) -> u32 {
        self.minutes
    }

    pub fn seconds(&self) -> Decimal {
        self.seconds
    }
}

fn split_sign(text: &str) -> (bool, &str) {
    match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn decimal(text: &str) -> Decimal {
        Decimal::from_str(text).unwrap()
    }

    fn options() -> FormatOptions {
        FormatOptions {
            grouping: false,
            ..FormatOptions::default()
        }
    }

    #[test]
    fn converts_decimal_degrees_to_dms_parts_and_back() {
        let dms = Dms::from_decimal(decimal("45.5"));
        assert_eq!(dms.degrees(), Decimal::from(45));
        assert_eq!(dms.minutes(), 30);
        assert_eq!(dms.seconds(), Decimal::ZERO);
        assert_eq!(dms.to_decimal_degrees(), decimal("45.5"));
        assert_eq!(dms.format(options()), "45°30'0\"");
        let dms = Dms::from_decimal(decimal("12.5843"));
        assert_eq!(dms.to_decimal_degrees(), decimal("12.5843"));
        assert!(dms.format(options()).starts_with("12°35'"));
        let negative = Dms::from_decimal(decimal("-1.25"));
        assert!(negative.negative());
        assert_eq!(negative.to_decimal_degrees(), decimal("-1.25"));
        assert_eq!(negative.format(options()), "-1°15'0\"");
    }

    #[test]
    fn zero_and_boundary_values_roundtrip() {
        let zero = Dms::from_decimal(Decimal::ZERO);
        assert_eq!(zero.format(options()), "0°0'0\"");
        assert_eq!(zero.to_decimal_degrees(), Decimal::ZERO);
        let dms = Dms::from_decimal(decimal("30"));
        assert_eq!(dms.format(options()), "30°0'0\"");
        assert_eq!(dms.to_decimal_degrees(), decimal("30"));
    }

    #[test]
    fn rounded_seconds_carry_into_minutes_and_degrees() {
        let third = Dms::from_decimal(decimal("0.3333333333333333333333333333"));
        assert_eq!(third.format(options()), "0°20'0\"");
        let almost = Dms::from_decimal(decimal("59.999999999999999999999999999"));
        assert_eq!(almost.format(options()), "60°0'0\"");
    }

    #[test]
    fn parses_canonical_symbol_notation() {
        let dms = Dms::parse("45°30'15\"").unwrap();
        assert_eq!(dms.format(options()), "45°30'15\"");
        assert_eq!(
            dms.to_decimal_degrees(),
            decimal("45.504166666666666666666666667")
        );
        let short = Dms::parse("45°30'").unwrap();
        assert_eq!(short.minutes(), 30);
        assert_eq!(short.seconds(), Decimal::ZERO);
        let degrees_only = Dms::parse("45°").unwrap();
        assert_eq!(degrees_only.format(options()), "45°0'0\"");
        let decimal_degrees = Dms::parse("45.5").unwrap();
        assert_eq!(decimal_degrees.format(options()), "45°30'0\"");
        assert_eq!(decimal_degrees.to_decimal_degrees(), decimal("45.5"));
        let negative = Dms::parse("-12°30'30\"").unwrap();
        assert!(negative.negative());
        assert_eq!(
            negative.to_decimal_degrees(),
            decimal("-12.508333333333333333333333333")
        );
    }

    #[test]
    fn parses_entry_dot_separators_for_degrees_minutes_seconds() {
        assert_eq!(
            Dms::parse_entry("45").unwrap().format(options()),
            "45°0'0\""
        );
        assert_eq!(
            Dms::parse_entry("45.30").unwrap().format(options()),
            "45°30'0\""
        );
        assert_eq!(
            Dms::parse_entry("45.30.15").unwrap().format(options()),
            "45°30'15\""
        );
        assert_eq!(
            Dms::parse_entry("-45.30.15").unwrap().to_decimal_degrees(),
            decimal("-45.504166666666666666666666667")
        );
        assert_eq!(
            Dms::parse_entry("45.").unwrap().format(options()),
            "45°0'0\""
        );
        assert_eq!(
            Dms::parse_entry("45.30.").unwrap().format(options()),
            "45°30'0\""
        );
    }

    #[test]
    fn parse_rejects_empty_malformed_and_out_of_range_values() {
        assert_eq!(Dms::parse(""), Err(DmsError::Empty));
        assert_eq!(Dms::parse_entry("  "), Err(DmsError::Empty));
        for invalid in ["abc", "45°x'", "45°30", "45.30.15.5", "45.30..15", "-°30'"] {
            assert_eq!(
                Dms::parse_entry(invalid),
                Err(DmsError::InvalidSyntax),
                "{invalid}"
            );
        }
        assert_eq!(Dms::parse("45°60'0\""), Err(DmsError::OutOfRange));
        assert_eq!(Dms::parse("45°10'60\""), Err(DmsError::OutOfRange));
        assert_eq!(Dms::parse_entry("45.60"), Err(DmsError::OutOfRange));
        assert_eq!(Dms::parse_entry("45.30.60"), Err(DmsError::OutOfRange));
    }
}
