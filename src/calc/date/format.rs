use crate::i18n::{Arg, DateUnit, Language, format_text, text_label};

use super::calendar::{Date, DateDifference, DateOffset, Weekday};

const MONTH_IDS: [&str; 12] = [
    "date_month_1",
    "date_month_2",
    "date_month_3",
    "date_month_4",
    "date_month_5",
    "date_month_6",
    "date_month_7",
    "date_month_8",
    "date_month_9",
    "date_month_10",
    "date_month_11",
    "date_month_12",
];

const MONTH_LONG_IDS: [&str; 12] = [
    "date_month_long_1",
    "date_month_long_2",
    "date_month_long_3",
    "date_month_long_4",
    "date_month_long_5",
    "date_month_long_6",
    "date_month_long_7",
    "date_month_long_8",
    "date_month_long_9",
    "date_month_long_10",
    "date_month_long_11",
    "date_month_long_12",
];

const WEEKDAY_SHORT_IDS: [&str; 7] = [
    "date_weekday_short_0",
    "date_weekday_short_1",
    "date_weekday_short_2",
    "date_weekday_short_3",
    "date_weekday_short_4",
    "date_weekday_short_5",
    "date_weekday_short_6",
];

const WEEKDAY_LONG_IDS: [&str; 7] = [
    "date_weekday_long_0",
    "date_weekday_long_1",
    "date_weekday_long_2",
    "date_weekday_long_3",
    "date_weekday_long_4",
    "date_weekday_long_5",
    "date_weekday_long_6",
];

fn indexed_text(language: Language, ids: &'static [&'static str], index: usize) -> &'static str {
    ids.get(index)
        .map(|id| text_label(language, id))
        .unwrap_or("")
}

pub fn month_name(language: Language, month: u8) -> &'static str {
    indexed_text(language, &MONTH_IDS, usize::from(month.saturating_sub(1)))
}

pub fn weekday_short_name(language: Language, weekday: Weekday) -> &'static str {
    indexed_text(language, &WEEKDAY_SHORT_IDS, usize::from(weekday.index()))
}

fn weekday_long_name(language: Language, weekday: Weekday) -> &'static str {
    indexed_text(language, &WEEKDAY_LONG_IDS, usize::from(weekday.index()))
}

fn month_long_name(language: Language, month: u8) -> &'static str {
    indexed_text(
        language,
        &MONTH_LONG_IDS,
        usize::from(month.saturating_sub(1)),
    )
}

pub fn format_long_date(date: Date, language: Language) -> String {
    let weekday = weekday_long_name(language, date.weekday());
    let month = month_long_name(language, date.month);
    let day = date.day.to_string();
    let year = date.year.to_string();
    format_text(
        language,
        "date_long",
        &[
            ("weekday", Arg::Str(weekday)),
            ("month", Arg::Str(month)),
            ("day", Arg::Str(&day)),
            ("year", Arg::Str(&year)),
        ],
    )
}

pub fn format_difference(difference: DateDifference, language: Language) -> String {
    if difference.is_zero() {
        return same_dates(language);
    }
    let mut parts = Vec::new();
    for (value, unit) in [
        (difference.years, DateUnit::Year),
        (difference.months, DateUnit::Month),
        (difference.weeks, DateUnit::Week),
        (difference.days, DateUnit::Day),
    ] {
        push_unit(&mut parts, value, unit, language);
    }
    parts.join(", ")
}

fn same_dates(language: Language) -> String {
    text_label(language, "date_same_dates").to_string()
}

pub fn format_offset(offset: DateOffset, language: Language) -> String {
    let mut parts = Vec::new();
    for (value, unit) in [
        (offset.years, DateUnit::Year),
        (offset.months, DateUnit::Month),
        (offset.weeks, DateUnit::Week),
        (offset.days, DateUnit::Day),
    ] {
        push_unit(&mut parts, value, unit, language);
    }
    if parts.is_empty() {
        zero_days(language)
    } else {
        parts.join(", ")
    }
}

pub fn format_total_days(days: i64, language: Language) -> String {
    format_text(
        language,
        "date_quantity_day",
        &[
            ("value", Arg::Num(days)),
            ("count", Arg::Num(crate::i18n::plural_count(language, days))),
        ],
    )
}

fn push_unit(parts: &mut Vec<String>, value: i32, unit: DateUnit, language: Language) {
    if value == 0 {
        return;
    }
    let id = match unit {
        DateUnit::Year => "date_quantity_year",
        DateUnit::Month => "date_quantity_month",
        DateUnit::Week => "date_quantity_week",
        DateUnit::Day => "date_quantity_day",
    };
    parts.push(format_text(
        language,
        id,
        &[
            ("value", Arg::Num(i64::from(value))),
            (
                "count",
                Arg::Num(crate::i18n::plural_count(language, i64::from(value))),
            ),
        ],
    ));
}

fn zero_days(language: Language) -> String {
    format_text(
        language,
        "date_quantity_day",
        &[
            ("value", Arg::Num(0)),
            ("count", Arg::Num(crate::i18n::plural_count(language, 0))),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u8, day: u8) -> Date {
        Date::new(year, month, day).unwrap()
    }

    #[test]
    fn long_dates_are_weekday_month_day_and_year_in_both_languages() {
        let new_year = date(2024, 1, 1);
        assert_eq!(
            format_long_date(new_year, Language::En),
            "Monday, January 1, 2024"
        );
        assert_eq!(
            format_long_date(new_year, Language::PtBr),
            "segunda-feira, 1 de janeiro de 2024"
        );

        let leap_day = date(2024, 2, 29);
        assert_eq!(
            format_long_date(leap_day, Language::En),
            "Thursday, February 29, 2024"
        );
        assert_eq!(
            format_long_date(leap_day, Language::PtBr),
            "quinta-feira, 29 de fevereiro de 2024"
        );
        let saturday = date(2023, 12, 30);
        assert_eq!(
            format_long_date(saturday, Language::En),
            "Saturday, December 30, 2023"
        );
        assert_eq!(
            format_long_date(saturday, Language::PtBr),
            "sábado, 30 de dezembro de 2023"
        );
    }

    #[test]
    fn localized_month_weekday_and_long_name_tables_cover_all_values() {
        for language in Language::ALL {
            for month in 1..=12 {
                assert!(!month_name(language, month).is_empty());
                assert!(!month_long_name(language, month).is_empty());
            }
            for weekday in Weekday::ALL {
                assert!(!weekday_short_name(language, weekday).is_empty());
                assert!(!weekday_long_name(language, weekday).is_empty());
            }
        }
        assert_eq!(month_name(Language::PtBr, 2), "Fevereiro");
        assert_eq!(weekday_short_name(Language::PtBr, Weekday::Saturday), "Sáb");
    }

    #[test]
    fn differences_and_offsets_use_singular_and_plural_unit_labels() {
        let one_year = DateDifference {
            years: 1,
            months: 0,
            weeks: 0,
            days: 0,
            total_days: 366,
        };
        assert_eq!(format_difference(one_year, Language::En), "1 year");
        assert_eq!(format_difference(one_year, Language::PtBr), "1 ano");

        let mixed = DateDifference {
            years: 1,
            months: 2,
            weeks: 1,
            days: 3,
            total_days: 435,
        };
        assert_eq!(
            format_difference(mixed, Language::En),
            "1 year, 2 months, 1 week, 3 days"
        );
        assert_eq!(
            format_difference(mixed, Language::PtBr),
            "1 ano, 2 meses, 1 semana, 3 dias"
        );

        let zero = DateDifference {
            years: 0,
            months: 0,
            weeks: 0,
            days: 0,
            total_days: 0,
        };
        assert_eq!(format_difference(zero, Language::En), "Same dates");
        assert_eq!(format_difference(zero, Language::PtBr), "Mesmas datas");
        assert!(zero.is_diff_in_days());
        let weeks = DateDifference {
            years: 0,
            months: 0,
            weeks: 4,
            days: 2,
            total_days: 30,
        };
        assert_eq!(format_difference(weeks, Language::En), "4 weeks, 2 days");
        assert!(!weeks.is_diff_in_days());

        let offset = DateOffset::new(1, 1, 1, 1);
        assert_eq!(
            format_offset(offset, Language::En),
            "1 year, 1 month, 1 week, 1 day"
        );
        assert_eq!(
            format_offset(offset, Language::PtBr),
            "1 ano, 1 mês, 1 semana, 1 dia"
        );
        assert_eq!(format_offset(DateOffset::ZERO, Language::En), "0 days");
        assert_eq!(format_offset(DateOffset::ZERO, Language::PtBr), "0 dias");
    }

    #[test]
    fn total_days_are_singular_for_one_and_plural_otherwise() {
        assert_eq!(format_total_days(1, Language::En), "1 day");
        assert_eq!(format_total_days(1, Language::PtBr), "1 dia");
        assert_eq!(format_total_days(428, Language::En), "428 days");
        assert_eq!(format_total_days(428, Language::PtBr), "428 dias");
        assert_eq!(format_total_days(-1, Language::En), "-1 day");
    }
}
