use crate::i18n::{Arg, Language, format_text};

use super::calendar::{Date, DateError, DateOffset};

#[derive(Clone, Copy)]
enum DateOrder {
    Mdy,
    Dmy,
    Ymd,
}

fn date_order(language: Language) -> DateOrder {
    match language {
        Language::En => DateOrder::Mdy,
        Language::Ja | Language::Ko | Language::ZhHans => DateOrder::Ymd,
        _ => DateOrder::Dmy,
    }
}

impl Date {
    pub fn parse_localized(text: &str, language: Language) -> Result<Self, DateError> {
        if let Ok(date) = Self::parse(text) {
            return Ok(date);
        }
        let trimmed = text.trim();
        let parts: Vec<&str> = trimmed.split(['/', '.']).collect();
        if parts.len() != 3 || !parts.iter().all(|part| is_digits(part)) {
            return Err(DateError::InvalidDate);
        }
        let (year_text, month_text, day_text) = match date_order(language) {
            DateOrder::Mdy => (parts[2], parts[0], parts[1]),
            DateOrder::Dmy => (parts[2], parts[1], parts[0]),
            DateOrder::Ymd => (parts[0], parts[1], parts[2]),
        };
        if year_text.len() != 4
            || !valid_part(month_text)
            || !valid_part(day_text)
            || parts.len() != 3
        {
            return Err(DateError::InvalidDate);
        }
        let year = year_text
            .parse::<i32>()
            .map_err(|_| DateError::InvalidDate)?;
        let month = month_text
            .parse::<u8>()
            .map_err(|_| DateError::InvalidDate)?;
        let day = day_text.parse::<u8>().map_err(|_| DateError::InvalidDate)?;
        Self::new(year, month, day)
    }
}

fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

fn valid_part(text: &str) -> bool {
    (1..=2).contains(&text.len()) && is_digits(text)
}

pub fn format_short_date(date: Date, language: Language) -> String {
    let month = format!("{:02}", date.month);
    let day = format!("{:02}", date.day);
    let year = format!("{:04}", date.year);
    format_text(
        language,
        "date_short",
        &[
            ("month", Arg::Str(&month)),
            ("day", Arg::Str(&day)),
            ("year", Arg::Str(&year)),
        ],
    )
}

impl Date {
    pub fn format_localized(self, language: Language) -> String {
        format_short_date(self, language)
    }
}

impl DateOffset {
    pub fn parse_component_input(text: &str) -> Option<i32> {
        let trimmed = text.trim();
        let (negative, digits) = match trimmed.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, trimmed.strip_prefix('+').unwrap_or(trimmed)),
        };
        if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        if negative {
            return Some(0);
        }
        let magnitude = digits.parse::<u64>().unwrap_or(u64::MAX);
        Some(magnitude.min(Self::MAX_COMPONENT as u64) as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_dates_follow_locale_and_round_trip_with_iso_fallback() {
        let leap = Date::new(2024, 2, 29).unwrap();
        assert_eq!(format_short_date(leap, Language::En), "02/29/2024");
        assert_eq!(format_short_date(leap, Language::PtBr), "29/02/2024");
        assert_eq!(leap.format_localized(Language::En), "02/29/2024");
        assert_eq!(leap.format_localized(Language::PtBr), "29/02/2024");
        for language in Language::ALL {
            let text = format_short_date(leap, language);
            assert_eq!(Date::parse_localized(&text, language), Ok(leap));
            assert_eq!(Date::parse_localized("2024-02-29", language), Ok(leap));
        }
        assert_eq!(Date::parse_localized("29/2/2024", Language::PtBr), Ok(leap));
        assert_eq!(Date::parse_localized("2/29/2024", Language::En), Ok(leap));
        assert_eq!(
            Date::parse_localized("29/02/2024", Language::En),
            Err(DateError::InvalidDate)
        );
        assert_eq!(format_short_date(leap, Language::De), "29.02.2024");
        assert_eq!(format_short_date(leap, Language::Ja), "2024/02/29");
        assert_eq!(format_short_date(leap, Language::Ko), "2024.02.29");
        assert_eq!(format_short_date(leap, Language::ZhHans), "2024/02/29");
        assert_eq!(format_short_date(leap, Language::Fr), "29/02/2024");
        assert_eq!(Date::parse_localized("29.02.2024", Language::De), Ok(leap));
        assert_eq!(Date::parse_localized("2024.02.29", Language::Ko), Ok(leap));
    }

    #[test]
    fn offset_component_input_parses_and_clamps() {
        assert_eq!(DateOffset::parse_component_input("0"), Some(0));
        assert_eq!(DateOffset::parse_component_input(" 42 "), Some(42));
        assert_eq!(DateOffset::parse_component_input("+7"), Some(7));
        assert_eq!(DateOffset::parse_component_input("999"), Some(999));
        assert_eq!(DateOffset::parse_component_input("1000"), Some(999));
        assert_eq!(
            DateOffset::parse_component_input("999999999999999999999999"),
            Some(999)
        );
        assert_eq!(DateOffset::parse_component_input("-1"), Some(0));
        assert_eq!(DateOffset::parse_component_input("-999999999999"), Some(0));
        assert_eq!(DateOffset::parse_component_input(""), None);
        assert_eq!(DateOffset::parse_component_input("1.5"), None);
        assert_eq!(DateOffset::parse_component_input("abc"), None);
    }
}
