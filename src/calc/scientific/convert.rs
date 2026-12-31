use rust_decimal::Decimal;

use super::super::calculator::CalcError;
use super::dms::Dms;

/// Converts decimal degrees to the official DD.MMSS numeric form.
pub fn decimal_degrees_to_dms_numeric(value: Decimal) -> Decimal {
    let dms = Dms::from_decimal(value);
    let mut result = dms.degrees();
    result += Decimal::from(dms.minutes()) / Decimal::from(100);
    result += dms.seconds() / Decimal::from(10000);
    if dms.negative() { -result } else { result }
}

/// Converts the official DD.MMSS numeric form back to decimal degrees.
pub fn dms_numeric_to_decimal(value: Decimal) -> Result<Decimal, CalcError> {
    let negative = value.is_sign_negative() && !value.is_zero();
    let total = value.abs();
    let degrees = total.trunc();
    let minutes_total = (total - degrees) * Decimal::from(100);
    let minutes = minutes_total.trunc();
    if minutes >= Decimal::from(60) {
        return Err(CalcError::InvalidInput);
    }
    let seconds = (minutes_total - minutes) * Decimal::from(100);
    if seconds >= Decimal::from(60) {
        return Err(CalcError::InvalidInput);
    }
    let total_seconds = minutes * Decimal::from(60) + seconds;
    let offset = total_seconds
        .checked_div(Decimal::from(3600))
        .ok_or(CalcError::Overflow)?;
    let result = (degrees + offset).round_dp(12);
    Ok(if negative { -result } else { result })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn decimal(text: &str) -> Decimal {
        Decimal::from_str(text).unwrap()
    }

    #[test]
    fn official_dms_numeric_roundtrip() {
        assert_eq!(
            decimal_degrees_to_dms_numeric(decimal("2.999")),
            decimal("2.59564")
        );
        assert_eq!(
            dms_numeric_to_decimal(decimal("2.59564")),
            Ok(decimal("2.999"))
        );
        assert_eq!(
            decimal_degrees_to_dms_numeric(decimal("45.5")),
            decimal("45.3")
        );
        assert_eq!(dms_numeric_to_decimal(decimal("45.3")), Ok(decimal("45.5")));
        assert_eq!(
            decimal_degrees_to_dms_numeric(decimal("-2.999")),
            decimal("-2.59564")
        );
        assert_eq!(
            dms_numeric_to_decimal(decimal("-2.59564")),
            Ok(decimal("-2.999"))
        );
    }

    #[test]
    fn dms_numeric_rejects_invalid_minutes_and_seconds() {
        assert_eq!(
            dms_numeric_to_decimal(decimal("2.6")),
            Err(CalcError::InvalidInput)
        );
        assert_eq!(
            dms_numeric_to_decimal(decimal("2.596")),
            Err(CalcError::InvalidInput)
        );
    }
}
