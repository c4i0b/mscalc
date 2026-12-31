use rust_decimal::Decimal;

use crate::calc::format::{FormatOptions, format_decimal};

use super::{Unit, UnitConverter};

const SUGGESTION_DIGITS: usize = 3;
const SUGGESTION_LIMIT: usize = 2;

pub fn about_equal_to(
    converter: &UnitConverter,
    source: Unit,
    value: Decimal,
) -> Vec<(Unit, String)> {
    about_equal_to_with(converter, source, value, FormatOptions::default())
}

pub fn about_equal_to_with(
    converter: &UnitConverter,
    source: Unit,
    value: Decimal,
    format: FormatOptions,
) -> Vec<(Unit, String)> {
    let mut candidates = Vec::new();
    for (index, &unit) in converter.category().units().iter().enumerate() {
        if unit == source || unit == converter.from_unit() || unit == converter.to_unit() {
            continue;
        }
        let Ok(converted) = UnitConverter::with_units(source, unit).and_then(|c| c.convert(value))
        else {
            continue;
        };
        let magnitude = converted.abs();
        if magnitude.is_zero() {
            continue;
        }
        let distance = if magnitude >= Decimal::ONE {
            magnitude
        } else {
            Decimal::ONE.checked_div(magnitude).unwrap_or(Decimal::MAX)
        };
        let options = FormatOptions {
            grouping: false,
            max_significant_digits: SUGGESTION_DIGITS,
            ..format
        };
        candidates.push((distance, index, unit, format_decimal(converted, options)));
    }
    candidates.sort_by(|left, right| left.0.cmp(&right.0).then_with(|| left.1.cmp(&right.1)));
    candidates
        .into_iter()
        .take(SUGGESTION_LIMIT)
        .map(|(_, _, unit, text)| (unit, text))
        .collect()
}
