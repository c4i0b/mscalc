use mscalc::calc::{
    Date, DateAction, DateCalculator, DateDifference, DateError, DateMode, DateOffset,
    DateOperation, DateResult,
};
use mscalc::i18n::Language;

fn ymd(year: i32, month: u8, day: u8) -> Date {
    Date::new(year, month, day).expect("valid test date")
}

fn diff(years: i32, months: i32, weeks: i32, days: i32, total_days: i64) -> DateDifference {
    DateDifference {
        years,
        months,
        weeks,
        days,
        total_days,
    }
}

#[test]
fn gregorian_leap_years_and_month_lengths() {
    assert!(Date::is_leap_year(2024));
    assert!(Date::is_leap_year(2000));
    assert!(!Date::is_leap_year(1900));
    assert!(!Date::is_leap_year(2100));
    assert!(!Date::is_leap_year(2023));

    assert_eq!(Date::days_in_month(2024, 2), Some(29));
    assert_eq!(Date::days_in_month(2023, 2), Some(28));
    assert_eq!(Date::days_in_month(2024, 4), Some(30));
    assert_eq!(Date::days_in_month(2024, 12), Some(31));
    assert_eq!(Date::days_in_month(2024, 0), None);
    assert_eq!(Date::days_in_month(2024, 13), None);
}

#[test]
#[rustfmt::skip]
fn date_validation_and_parsing() {
    assert_eq!(ymd(2024, 2, 29).to_string(), "2024-02-29");
    assert_eq!(Date::from_ymd(2023, 1, 1), Ok(ymd(2023, 1, 1)));
    assert_eq!(Date::new(2023, 2, 29), Err(DateError::InvalidDate));
    assert_eq!(Date::new(1900, 2, 29), Err(DateError::InvalidDate));
    assert_eq!(Date::new(2024, 4, 31), Err(DateError::InvalidDate));
    assert_eq!(Date::new(2024, 0, 1), Err(DateError::InvalidDate));
    assert_eq!(Date::new(2024, 13, 1), Err(DateError::InvalidDate));
    assert_eq!(Date::new(2024, 1, 0), Err(DateError::InvalidDate));
    assert_eq!(Date::new(0, 1, 1), Err(DateError::OutOfRange));
    assert_eq!(Date::new(-1, 1, 1), Err(DateError::OutOfRange));
    assert_eq!(Date::new(10000, 1, 1), Err(DateError::OutOfRange));

    assert_eq!(Date::parse("2024-02-29"), Ok(ymd(2024, 2, 29)));
    assert_eq!(Date::parse(" 2024-02-29 "), Ok(ymd(2024, 2, 29)));
    assert_eq!(Date::parse("2023-02-29"), Err(DateError::InvalidDate));
    assert_eq!(Date::parse("2024-2-29"), Err(DateError::InvalidDate));
    assert_eq!(Date::parse("2024/02/29"), Err(DateError::InvalidDate));
    assert_eq!(Date::parse("not-a-date"), Err(DateError::InvalidDate));
    assert_eq!(Date::parse("0000-01-01"), Err(DateError::OutOfRange));
    assert_eq!(Date::parse_localized("29/02/2024", Language::PtBr), Ok(ymd(2024, 2, 29)));
    assert_eq!(Date::parse_localized("02/29/2024", Language::En), Ok(ymd(2024, 2, 29)));
    assert_eq!(Date::parse_localized("29/02/2024", Language::En), Err(DateError::InvalidDate));
    assert_eq!(Date::parse_localized("2024-02-29", Language::PtBr), Ok(ymd(2024, 2, 29)));
    assert_eq!(DateError::InvalidDate.message(), "Invalid date");
    assert_eq!(DateError::OutOfRange.message(), "Date out of range");
}

#[test]
fn date_difference_examples() {
    let same = Date::difference(ymd(2024, 1, 1), ymd(2024, 1, 1));
    assert_eq!(same, diff(0, 0, 0, 0, 0));
    assert!(same.is_zero());
    assert!(same.is_diff_in_days());

    let days = Date::difference(ymd(2024, 1, 1), ymd(2024, 1, 31));
    assert_eq!(days, diff(0, 0, 4, 2, 30));
    assert!(!days.is_diff_in_days());

    let months = Date::difference(ymd(2024, 1, 1), ymd(2024, 3, 1));
    assert_eq!(months, diff(0, 2, 0, 0, 60));

    let year = Date::difference(ymd(2023, 1, 1), ymd(2024, 1, 1));
    assert_eq!(year, diff(1, 0, 0, 0, 365));

    let leap_year = Date::difference(ymd(2024, 1, 1), ymd(2025, 1, 1));
    assert_eq!(leap_year, diff(1, 0, 0, 0, 366));

    let leap_day = Date::difference(ymd(2024, 2, 28), ymd(2024, 3, 1));
    assert_eq!(leap_day, diff(0, 0, 0, 2, 2));

    let leap_birthday = Date::difference(ymd(2024, 2, 29), ymd(2025, 2, 28));
    assert_eq!(leap_birthday, diff(1, 0, 0, 0, 365));

    let month_end = Date::difference(ymd(2024, 1, 31), ymd(2024, 2, 29));
    assert_eq!(month_end, diff(0, 1, 0, 0, 29));

    let month_rollover = Date::difference(ymd(2024, 1, 31), ymd(2024, 3, 1));
    assert_eq!(month_rollover, diff(0, 1, 0, 1, 30));

    let reversed = Date::difference(ymd(2024, 3, 1), ymd(2024, 1, 1));
    assert_eq!(reversed, months);

    let century = Date::difference(ymd(2000, 1, 1), ymd(2100, 1, 1));
    assert_eq!(century, diff(100, 0, 0, 0, 36525));

    assert_eq!(ymd(2024, 1, 1).days_between(ymd(2024, 3, 1)), 60);
    assert_eq!(ymd(2024, 3, 1).days_between(ymd(2024, 1, 1)), -60);
}

#[test]
fn add_and_subtract_years_with_leap_clamping() {
    assert_eq!(ymd(2024, 2, 29).add_years(1), Ok(ymd(2025, 2, 28)));
    assert_eq!(ymd(2024, 2, 29).add_years(4), Ok(ymd(2028, 2, 29)));
    assert_eq!(ymd(2024, 2, 29).add_years(-1), Ok(ymd(2023, 2, 28)));
    assert_eq!(ymd(2024, 2, 29).add_years(-4), Ok(ymd(2020, 2, 29)));
    assert_eq!(ymd(2024, 2, 29).add_years(0), Ok(ymd(2024, 2, 29)));
}

#[test]
fn add_and_subtract_months_with_clamping() {
    assert_eq!(ymd(2024, 1, 31).add_months(1), Ok(ymd(2024, 2, 29)));
    assert_eq!(ymd(2023, 1, 31).add_months(1), Ok(ymd(2023, 2, 28)));
    assert_eq!(ymd(2024, 3, 31).add_months(1), Ok(ymd(2024, 4, 30)));
    assert_eq!(ymd(2024, 1, 31).add_months(-1), Ok(ymd(2023, 12, 31)));
    assert_eq!(ymd(2024, 3, 31).add_months(-1), Ok(ymd(2024, 2, 29)));
    assert_eq!(ymd(2023, 3, 31).add_months(-1), Ok(ymd(2023, 2, 28)));
    assert_eq!(ymd(2024, 12, 31).add_months(2), Ok(ymd(2025, 2, 28)));
    assert_eq!(ymd(2024, 1, 31).add_months(13), Ok(ymd(2025, 2, 28)));
    assert_eq!(ymd(2024, 1, 31).add_months(-13), Ok(ymd(2022, 12, 31)));
}

#[test]
fn add_and_subtract_days_and_weeks() {
    assert_eq!(ymd(2024, 2, 28).add_days(1), Ok(ymd(2024, 2, 29)));
    assert_eq!(ymd(2024, 2, 28).add_days(2), Ok(ymd(2024, 3, 1)));
    assert_eq!(ymd(2023, 2, 28).add_days(1), Ok(ymd(2023, 3, 1)));
    assert_eq!(ymd(2024, 3, 1).add_days(-1), Ok(ymd(2024, 2, 29)));
    assert_eq!(ymd(2023, 12, 31).add_days(1), Ok(ymd(2024, 1, 1)));
    assert_eq!(ymd(2024, 1, 1).add_days(-1), Ok(ymd(2023, 12, 31)));
    assert_eq!(ymd(2024, 2, 20).add_weeks(2), Ok(ymd(2024, 3, 5)));
    assert_eq!(ymd(2024, 3, 5).add_weeks(-2), Ok(ymd(2024, 2, 20)));
}

#[test]
fn combined_offsets_follow_add_and_subtract_order() {
    let offset = DateOffset::new(1, 1, 1, 1);
    assert_eq!(ymd(2024, 1, 31).add_offset(offset), Ok(ymd(2025, 3, 8)));

    let offset = DateOffset::new(0, 1, 0, 1);
    assert_eq!(
        ymd(2024, 3, 31).subtract_offset(offset),
        Ok(ymd(2024, 2, 29))
    );
    assert_eq!(ymd(2024, 3, 31).add_offset(offset), Ok(ymd(2024, 5, 1)));

    let leap = DateOffset::new(1, 0, 0, 0);
    assert_eq!(ymd(2024, 2, 29).subtract_offset(leap), Ok(ymd(2023, 2, 28)));
}

#[test]
fn out_of_range_arithmetic_reports_errors() {
    assert_eq!(ymd(1, 1, 1).add_days(-1), Err(DateError::OutOfRange));
    assert_eq!(ymd(9999, 12, 31).add_days(1), Err(DateError::OutOfRange));
    assert_eq!(ymd(9999, 1, 1).add_years(1), Err(DateError::OutOfRange));
    assert_eq!(ymd(1, 1, 1).add_years(-1), Err(DateError::OutOfRange));
    assert_eq!(ymd(9999, 12, 15).add_months(1), Err(DateError::OutOfRange));
    assert_eq!(ymd(1, 1, 15).add_months(-1), Err(DateError::OutOfRange));
    assert_eq!(ymd(1, 1, 1).add_days(i32::MAX), Err(DateError::OutOfRange));
    assert_eq!(
        ymd(9999, 12, 31).add_weeks(i32::MAX),
        Err(DateError::OutOfRange)
    );
}

#[test]
fn calculator_difference_mode() {
    let mut calc = DateCalculator::with_today(ymd(2024, 1, 1));
    assert_eq!(calc.mode(), DateMode::Difference);
    assert_eq!(calc.error(), None);
    assert_eq!(calc.display(), "Same dates");
    assert_eq!(calc.expression(), "2024-01-01 to 2024-01-01 (0 days total)");

    calc.handle(DateAction::SetFrom(ymd(2024, 1, 1)));
    calc.handle(DateAction::SetTo(ymd(2024, 3, 1)));
    assert_eq!(calc.display(), "2 months");
    assert_eq!(
        calc.expression(),
        "2024-01-01 to 2024-03-01 (60 days total)"
    );
    assert_eq!(
        calc.result(),
        Some(DateResult::Difference(diff(0, 2, 0, 0, 60)))
    );

    calc.handle(DateAction::SetFrom(ymd(2024, 1, 1)));
    calc.handle(DateAction::SetTo(ymd(2025, 3, 4)));
    assert_eq!(calc.display(), "1 year, 2 months, 3 days");
    assert_eq!(
        calc.expression(),
        "2024-01-01 to 2025-03-04 (428 days total)"
    );
    calc.handle(DateAction::SetTo(ymd(2024, 1, 31)));
    assert_eq!(calc.display(), "4 weeks, 2 days");
}

#[test]
fn calculator_add_subtract_mode() {
    let mut calc = DateCalculator::with_today(ymd(2024, 1, 1));
    calc.handle(DateAction::SetMode(DateMode::AddSubtract));
    calc.handle(DateAction::SetOperation(DateOperation::Add));
    calc.handle(DateAction::SetStart(ymd(2024, 1, 31)));
    calc.handle(DateAction::SetYears(1));
    calc.handle(DateAction::SetMonths(1));
    calc.handle(DateAction::SetWeeks(1));
    calc.handle(DateAction::SetDays(1));
    calc.handle(DateAction::Calculate);

    assert_eq!(calc.display(), "2025-03-08");
    assert_eq!(
        calc.expression(),
        "2024-01-31 + 1 year, 1 month, 1 week, 1 day = 2025-03-08"
    );
    assert_eq!(calc.result(), Some(DateResult::Date(ymd(2025, 3, 8))));
    assert_eq!(calc.error(), None);

    calc.handle(DateAction::SetStart(ymd(2024, 3, 31)));
    calc.handle(DateAction::SetOperation(DateOperation::Subtract));
    calc.handle(DateAction::SetYears(0));
    calc.handle(DateAction::SetMonths(1));
    calc.handle(DateAction::SetWeeks(0));
    calc.handle(DateAction::SetDays(1));
    assert_eq!(calc.display(), "2024-02-29");
    assert_eq!(
        calc.expression(),
        "2024-03-31 - 1 month, 1 day = 2024-02-29"
    );
}

#[test]
fn calculator_errors_and_recovery() {
    let mut calc = DateCalculator::with_today(ymd(2024, 1, 1));
    calc.handle(DateAction::SetFromText("2023-02-29".to_string()));
    assert_eq!(calc.error(), Some(DateError::InvalidDate));
    assert_eq!(calc.display(), "Invalid date");
    assert_eq!(calc.expression(), "");
    assert_eq!(calc.result(), None);

    calc.handle(DateAction::SetFromText("2024-02-29".to_string()));
    assert_eq!(calc.error(), None);
    assert_eq!(calc.display(), "1 month, 4 weeks");

    calc.handle(DateAction::SetMode(DateMode::AddSubtract));
    calc.handle(DateAction::SetStartText("garbage".to_string()));
    assert_eq!(calc.error(), Some(DateError::InvalidDate));
    assert_eq!(calc.display(), "Invalid date");

    calc.handle(DateAction::SetStartText("9999-12-31".to_string()));
    calc.handle(DateAction::SetDays(1));
    assert_eq!(calc.error(), Some(DateError::OutOfRange));
    assert_eq!(calc.display(), "Date out of range");
    assert_eq!(calc.result(), None);

    calc.handle(DateAction::SetDays(0));
    assert_eq!(calc.error(), None);
    assert_eq!(calc.display(), "9999-12-31");
    assert_eq!(calc.expression(), "9999-12-31 + 0 days = 9999-12-31");
}

#[test]
fn offset_totals_and_bounds_follow_component_order() {
    let offset = DateOffset::new(1, 2, 3, 4);
    assert_eq!(offset.total_days(), 25);
    assert_eq!(DateOffset::new(0, 0, -1, 2).total_days(), 2);
    assert_eq!(DateOffset::new(0, 0, 0, i32::MAX).total_days(), 999);
    assert_eq!(DateOffset::new(0, 0, 999, 0).total_days(), 6993);
    assert_eq!(DateOffset::clamp_component(-1), 0);
    assert_eq!(DateOffset::clamp_component(1000), 999);
    assert_eq!(DateOffset::ZERO.total_days(), 0);
    assert!(DateOffset::ZERO.is_zero());
    assert!(!offset.is_zero());

    let negative = DateOffset {
        years: -1,
        months: -1,
        weeks: -1,
        days: -1,
    };
    assert_eq!(ymd(2024, 3, 31).add_offset(negative), Ok(ymd(2023, 2, 20)));
    assert_eq!(
        ymd(2024, 1, 1).subtract_offset(DateOffset::new(0, 0, 1, 2)),
        Ok(ymd(2023, 12, 23))
    );
    let negative_day = DateOffset {
        days: -5,
        ..DateOffset::ZERO
    };
    assert_eq!(
        ymd(2024, 1, 1).subtract_offset(negative_day),
        Ok(ymd(2024, 1, 6))
    );
}

#[test]
fn leap_day_century_and_year_boundary_edges() {
    assert_eq!(ymd(1900, 2, 28).add_days(1), Ok(ymd(1900, 3, 1)));
    assert_eq!(ymd(2000, 2, 28).add_days(1), Ok(ymd(2000, 2, 29)));
    assert_eq!(ymd(2000, 2, 29).add_years(100), Ok(ymd(2100, 2, 28)));
    assert_eq!(ymd(2024, 2, 29).add_months(12), Ok(ymd(2025, 2, 28)));
    assert_eq!(ymd(2024, 12, 31).add_months(1), Ok(ymd(2025, 1, 31)));
    assert_eq!(ymd(2024, 1, 1).add_months(-1), Ok(ymd(2023, 12, 1)));
    assert_eq!(ymd(2024, 2, 29).add_weeks(52), Ok(ymd(2025, 2, 27)));

    assert_eq!(ymd(1900, 2, 28).days_between(ymd(1900, 3, 1)), 1);
    assert_eq!(ymd(2000, 2, 28).days_between(ymd(2000, 3, 1)), 2);
    assert_eq!(ymd(1, 1, 1).days_between(ymd(9999, 12, 31)), 3_652_058);

    let full = Date::difference(ymd(1, 1, 1), ymd(9999, 12, 31));
    assert_eq!(full, diff(9998, 11, 4, 2, 3_652_058));

    let century = Date::difference(ymd(1900, 2, 28), ymd(1900, 3, 1));
    assert_eq!(century.total_days, 1);
    assert_eq!(
        Date::difference(ymd(2023, 12, 31), ymd(2024, 1, 1)).total_days,
        1
    );
}

#[test]
fn negative_offset_and_out_of_range_subtraction_edges() {
    assert_eq!(
        ymd(1, 1, 1).subtract_offset(DateOffset::new(0, 0, 0, 1)),
        Err(DateError::OutOfRange)
    );
    assert_eq!(
        ymd(1, 1, 1).subtract_offset(DateOffset::new(1, 0, 0, 0)),
        Err(DateError::OutOfRange)
    );
    assert_eq!(DateOffset::new(0, 0, 0, -1), DateOffset::ZERO);
    assert_eq!(
        ymd(9999, 12, 31).add_offset(DateOffset::new(0, 0, 0, 1)),
        Err(DateError::OutOfRange)
    );
    let huge = DateOffset {
        weeks: i32::MAX,
        ..DateOffset::ZERO
    };
    assert_eq!(ymd(2024, 1, 1).add_offset(huge), Err(DateError::OutOfRange));
    assert_eq!(Date::new(2024, 2, 30), Err(DateError::InvalidDate));
    assert_eq!(Date::parse("9999-12-32"), Err(DateError::InvalidDate));
    assert_eq!(Date::parse("2024-13-01"), Err(DateError::InvalidDate));
    assert_eq!(Date::parse("2024-00-01"), Err(DateError::InvalidDate));
    assert_eq!(Date::parse("10000-01-01"), Err(DateError::InvalidDate));
    assert_eq!(Date::parse("2024-01-01-01"), Err(DateError::InvalidDate));
}

#[test]
fn copy_text_matches_shown_localized_text_for_results_and_errors() {
    let mut calc = DateCalculator::with_today(ymd(2024, 1, 1));
    assert_eq!(calc.copy_text(), "Same dates");
    assert_eq!(calc.copy_text_localized(Language::PtBr), "Mesmas datas");
    calc.handle(DateAction::SetFrom(ymd(2024, 1, 1)));
    calc.handle(DateAction::SetTo(ymd(2024, 1, 31)));
    assert_eq!(calc.copy_text(), "4 weeks, 2 days");
    assert_eq!(
        calc.copy_text_localized(Language::PtBr),
        "4 semanas, 2 dias"
    );
    calc.handle(DateAction::SetTo(ymd(2024, 3, 1)));
    assert_eq!(calc.copy_text(), "2 months");
    calc.handle(DateAction::SetMode(DateMode::AddSubtract));
    calc.handle(DateAction::SetStart(ymd(2024, 2, 29)));
    calc.handle(DateAction::SetYears(1));
    assert_eq!(calc.copy_text(), "Friday, February 28, 2025");
    assert_eq!(
        calc.copy_text_localized(Language::PtBr),
        "sexta-feira, 28 de fevereiro de 2025"
    );
    calc.handle(DateAction::SetStartText("bad".to_string()));
    assert_eq!(calc.copy_text(), "Invalid date");
}

#[test]
fn calculator_clear_and_mode_switch_copy_from_and_start() {
    let mut calc = DateCalculator::with_today(ymd(2024, 1, 1));
    calc.handle(DateAction::SetFrom(ymd(2024, 1, 5)));
    calc.handle(DateAction::SetTo(ymd(2024, 1, 31)));
    calc.handle(DateAction::SetMode(DateMode::Difference));
    assert_eq!(calc.from(), ymd(2024, 1, 5));

    calc.handle(DateAction::SetMode(DateMode::AddSubtract));
    assert_eq!(calc.start(), ymd(2024, 1, 5));
    assert_eq!(calc.from(), ymd(2024, 1, 5));
    assert_eq!(calc.to(), ymd(2024, 1, 31));
    calc.handle(DateAction::SetStart(ymd(2024, 1, 31)));
    calc.handle(DateAction::SetMonths(1));
    assert_eq!(calc.display(), "2024-02-29");

    calc.handle(DateAction::SetMode(DateMode::Difference));
    assert_eq!(calc.from(), ymd(2024, 1, 31));
    assert_eq!(calc.start(), ymd(2024, 1, 31));
    assert_eq!(calc.to(), ymd(2024, 1, 31));
    assert_eq!(calc.display(), "Same dates");

    calc.handle(DateAction::Clear);
    assert_eq!(calc.mode(), DateMode::Difference);
    assert_eq!(calc.from(), ymd(2024, 1, 1));
    assert_eq!(calc.to(), ymd(2024, 1, 1));
    assert_eq!(calc.start(), ymd(2024, 1, 1));
    assert_eq!(calc.offset(), DateOffset::ZERO);
    assert_eq!(calc.display(), "Same dates");
    assert_eq!(calc.expression(), "2024-01-01 to 2024-01-01 (0 days total)");
}

#[test]
fn calculator_clamps_offset_components_to_official_bounds() {
    let mut calc = DateCalculator::with_today(ymd(2024, 1, 1));
    calc.handle(DateAction::SetMode(DateMode::AddSubtract));
    calc.handle(DateAction::SetYears(-5));
    calc.handle(DateAction::SetMonths(1000));
    calc.handle(DateAction::SetWeeks(7));
    calc.handle(DateAction::SetDays(-1));
    assert_eq!(calc.offset(), DateOffset::new(0, 999, 7, 0));
    assert_eq!(calc.offset().months, 999);
    calc.handle(DateAction::SetYears(i32::MAX));
    assert_eq!(calc.offset().years, 999);
}

#[test]
fn default_calculator_starts_from_today_and_with_today_is_deterministic() {
    let today = Date::today();
    let calc = DateCalculator::new();
    assert!(calc.from().days_between(today).abs() <= 1);
    assert_eq!(calc.from(), calc.to());
    assert_eq!(calc.from(), calc.start());

    let fixed = ymd(2024, 1, 1);
    let mut fixed_calc = DateCalculator::with_today(fixed);
    assert_eq!(DateCalculator::new_with_today(fixed).today(), fixed);
    assert_eq!(fixed_calc.today(), fixed);
    assert_eq!(fixed_calc.from(), fixed);
    assert_eq!(fixed_calc.to(), fixed);
    assert_eq!(fixed_calc.start(), fixed);
    fixed_calc.handle(DateAction::SetFrom(ymd(2025, 2, 3)));
    fixed_calc.handle(DateAction::Clear);
    assert_eq!(fixed_calc.from(), fixed);
    assert_eq!(fixed_calc.display(), "Same dates");
    assert_eq!(
        fixed_calc.expression(),
        "2024-01-01 to 2024-01-01 (0 days total)"
    );
}

#[test]
fn utc_civil_date_conversion_pins_today_seam() {
    assert_eq!(Date::from_unix_seconds(0), Ok(ymd(1970, 1, 1)));
    assert_eq!(Date::from_unix_seconds(1_704_067_200), Ok(ymd(2024, 1, 1)));
    assert_eq!(Date::from_unix_seconds(1_709_164_800), Ok(ymd(2024, 2, 29)));
    assert_eq!(Date::from_unix_seconds(-1), Ok(ymd(1969, 12, 31)));
    assert_eq!(
        Date::from_unix_seconds(253_402_300_800),
        Err(DateError::OutOfRange)
    );
    let today = Date::today();
    assert!((2024..=9999).contains(&today.year));
    assert_eq!(Date::parse(&today.to_string()), Ok(today));
}

#[test]
fn local_timezone_offset_seam_handles_date_boundaries() {
    assert_eq!(
        Date::from_unix_seconds_with_offset(1_704_067_199, 3_600),
        Ok(ymd(2024, 1, 1))
    );
    assert_eq!(
        Date::from_unix_seconds_with_offset(1_704_067_200, -3_600),
        Ok(ymd(2023, 12, 31))
    );
    assert_eq!(
        Date::from_unix_seconds_with_offset(1_704_067_200, 14 * 3_600),
        Ok(ymd(2024, 1, 1))
    );
    assert_eq!(
        Date::from_unix_seconds_with_offset(1_709_164_800, -1),
        Ok(ymd(2024, 2, 28))
    );
    assert_eq!(
        Date::from_unix_seconds_with_offset(1_709_164_800, 0),
        Ok(ymd(2024, 2, 29))
    );
    let utc_today = Date::from_unix_seconds(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64,
    )
    .unwrap();
    assert!(Date::today().days_between(utc_today).abs() <= 1);
}
