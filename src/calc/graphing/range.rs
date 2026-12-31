use std::fmt;

use super::Viewport;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RangeError {
    Empty,
    Invalid(String),
    NotFinite(String),
    Order,
    Bounds,
}

impl RangeError {
    pub fn message(&self) -> String {
        match self {
            RangeError::Empty => "Enter both x-min and x-max".to_string(),
            RangeError::Invalid(text) => format!("'{text}' is not a number"),
            RangeError::NotFinite(text) => format!("'{text}' must be a finite number"),
            RangeError::Order => "x-min must be less than x-max".to_string(),
            RangeError::Bounds => "Range is too large or out of bounds".to_string(),
        }
    }
}

impl fmt::Display for RangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message())
    }
}

impl std::error::Error for RangeError {}

/// Parses one editable range bound, rejecting empty and non-finite input.
pub fn parse_bound(text: &str) -> Result<f64, RangeError> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(RangeError::Empty);
    }
    let value: f64 = trimmed
        .parse()
        .map_err(|_| RangeError::Invalid(trimmed.to_string()))?;
    if !value.is_finite() {
        return Err(RangeError::NotFinite(trimmed.to_string()));
    }
    Ok(value)
}

/// Validates an edited x range and builds a viewport. Any error leaves the
/// caller free to keep the previous valid viewport.
pub fn edited_range(x_min_text: &str, x_max_text: &str) -> Result<Viewport, RangeError> {
    let x_min = parse_bound(x_min_text)?;
    let x_max = parse_bound(x_max_text)?;
    if x_max <= x_min {
        return Err(RangeError::Order);
    }
    Viewport::from_range(x_min, x_max).ok_or(RangeError::Bounds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edited_range_accepts_valid_bounds_and_trims_whitespace() {
        let viewport = edited_range(" -2.5 ", " 4 ").unwrap();
        assert_eq!(viewport.x_min(), -2.5);
        assert_eq!(viewport.x_max(), 4.0);
    }

    #[test]
    fn edited_range_rejects_empty_invalid_order_and_out_of_bounds() {
        assert_eq!(edited_range("", "1"), Err(RangeError::Empty));
        assert_eq!(edited_range("1", "  "), Err(RangeError::Empty));
        assert!(matches!(
            edited_range("abc", "1"),
            Err(RangeError::Invalid(_))
        ));
        assert!(matches!(
            edited_range("NaN", "1"),
            Err(RangeError::NotFinite(_))
        ));
        assert!(matches!(
            edited_range("inf", "1"),
            Err(RangeError::NotFinite(_))
        ));
        assert_eq!(edited_range("2", "2"), Err(RangeError::Order));
        assert_eq!(edited_range("3", "2"), Err(RangeError::Order));
        assert_eq!(edited_range("-1e12", "1e12"), Err(RangeError::Bounds));
        assert!(!RangeError::Order.message().is_empty());
        assert_eq!(RangeError::Order.to_string(), RangeError::Order.message());
    }
}
