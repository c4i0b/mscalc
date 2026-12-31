use std::fmt;

use super::Viewport;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum YRangeError {
    Empty,
    Invalid(String),
    NotFinite(String),
    Order,
    Bounds,
}

impl YRangeError {
    pub fn message(&self) -> String {
        match self {
            Self::Empty => "Enter both y-min and y-max".to_string(),
            Self::Invalid(text) => format!("'{text}' is not a number"),
            Self::NotFinite(text) => format!("'{text}' must be a finite number"),
            Self::Order => "y-min must be less than y-max".to_string(),
            Self::Bounds => "Y range is too large or out of bounds".to_string(),
        }
    }
}

impl fmt::Display for YRangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message())
    }
}

impl std::error::Error for YRangeError {}

/// Vertical plot range. Automatic is the default; manual bounds override the
/// sampled range after validation.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum YRange {
    #[default]
    Auto,
    Manual {
        min: f64,
        max: f64,
    },
}

impl YRange {
    pub fn from_text(min_text: &str, max_text: &str) -> Result<Self, YRangeError> {
        let min = parse_y_bound(min_text)?;
        let max = parse_y_bound(max_text)?;
        if max <= min {
            return Err(YRangeError::Order);
        }
        if Viewport::from_range(min, max).is_none() {
            return Err(YRangeError::Bounds);
        }
        Ok(Self::Manual { min, max })
    }

    pub fn is_auto(&self) -> bool {
        matches!(self, Self::Auto)
    }

    pub fn bounds(&self) -> Option<(f64, f64)> {
        match self {
            Self::Auto => None,
            Self::Manual { min, max } => Some((*min, *max)),
        }
    }

    /// Resolves the visible vertical range, preferring explicit manual bounds.
    pub fn resolve(&self, auto: Option<(f64, f64)>) -> Option<(f64, f64)> {
        match self {
            Self::Auto => auto,
            Self::Manual { min, max } => Some((*min, *max)),
        }
    }
}

fn parse_y_bound(text: &str) -> Result<f64, YRangeError> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(YRangeError::Empty);
    }
    let value: f64 = trimmed
        .parse()
        .map_err(|_| YRangeError::Invalid(trimmed.to_string()))?;
    if !value.is_finite() {
        return Err(YRangeError::NotFinite(trimmed.to_string()));
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_range_validates_and_trims_bounds() {
        let range = YRange::from_text(" -2.5 ", "4").unwrap();
        assert!(!range.is_auto());
        assert_eq!(range.bounds(), Some((-2.5, 4.0)));
        assert_eq!(range.resolve(Some((-1.0, 1.0))), Some((-2.5, 4.0)));
        assert_eq!(YRange::Auto.resolve(Some((-1.0, 1.0))), Some((-1.0, 1.0)));
        assert_eq!(YRange::Auto.resolve(None), None);
    }

    #[test]
    fn rejects_empty_invalid_order_and_out_of_bounds() {
        assert_eq!(YRange::from_text("", "1"), Err(YRangeError::Empty));
        assert_eq!(YRange::from_text("1", "  "), Err(YRangeError::Empty));
        assert!(matches!(
            YRange::from_text("abc", "1"),
            Err(YRangeError::Invalid(_))
        ));
        assert!(matches!(
            YRange::from_text("NaN", "1"),
            Err(YRangeError::NotFinite(_))
        ));
        assert!(matches!(
            YRange::from_text("inf", "1"),
            Err(YRangeError::NotFinite(_))
        ));
        assert_eq!(YRange::from_text("2", "2"), Err(YRangeError::Order));
        assert_eq!(YRange::from_text("3", "2"), Err(YRangeError::Order));
        assert_eq!(YRange::from_text("-1e12", "1e12"), Err(YRangeError::Bounds));
        let error = YRangeError::Order;
        assert_eq!(error.to_string(), "y-min must be less than y-max");
        assert!(!YRangeError::Bounds.message().is_empty());
    }
}
