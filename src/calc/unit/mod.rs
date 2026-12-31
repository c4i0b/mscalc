use crate::calc::format::{FormatOptions, format_decimal};
use convert::{convert_factor, convert_temperature};
use rust_decimal::Decimal;
use std::fmt;
use units::{
    ANGLE_UNITS, AREA_UNITS, DATA_UNITS, ENERGY_UNITS, LENGTH_UNITS, MASS_UNITS, POWER_UNITS,
    PRESSURE_UNITS, SPEED_UNITS, TEMPERATURE_UNITS, TIME_UNITS, VOLUME_UNITS,
};

mod convert;
mod input;
mod names;
mod suggest;
mod units;

#[cfg(test)]
mod tests;

pub use input::{
    DISPLAY_SIGNIFICANT_DIGITS, MAX_INPUT_DIGITS, UnitInput, UnitInputError, UnitSide,
    format_display_value, format_display_value_with, localize_input_text,
};
pub use suggest::{about_equal_to, about_equal_to_with};
pub use units::Unit;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum UnitCategory {
    Length,
    Mass,
    Temperature,
    #[default]
    Volume,
    Area,
    Speed,
    Time,
    Data,
    Angle,
    Energy,
    Power,
    Pressure,
}

impl UnitCategory {
    pub const ALL: [UnitCategory; 12] = [
        UnitCategory::Volume,
        UnitCategory::Length,
        UnitCategory::Mass,
        UnitCategory::Temperature,
        UnitCategory::Energy,
        UnitCategory::Area,
        UnitCategory::Speed,
        UnitCategory::Time,
        UnitCategory::Power,
        UnitCategory::Data,
        UnitCategory::Pressure,
        UnitCategory::Angle,
    ];

    pub fn label(self) -> &'static str {
        match self {
            UnitCategory::Length => "Length",
            UnitCategory::Mass => "Weight and mass",
            UnitCategory::Temperature => "Temperature",
            UnitCategory::Volume => "Volume",
            UnitCategory::Area => "Area",
            UnitCategory::Speed => "Speed",
            UnitCategory::Time => "Time",
            UnitCategory::Data => "Data",
            UnitCategory::Angle => "Angle",
            UnitCategory::Energy => "Energy",
            UnitCategory::Power => "Power",
            UnitCategory::Pressure => "Pressure",
        }
    }

    pub fn units(self) -> &'static [Unit] {
        match self {
            UnitCategory::Length => LENGTH_UNITS,
            UnitCategory::Mass => MASS_UNITS,
            UnitCategory::Temperature => TEMPERATURE_UNITS,
            UnitCategory::Volume => VOLUME_UNITS,
            UnitCategory::Area => AREA_UNITS,
            UnitCategory::Speed => SPEED_UNITS,
            UnitCategory::Time => TIME_UNITS,
            UnitCategory::Data => DATA_UNITS,
            UnitCategory::Angle => ANGLE_UNITS,
            UnitCategory::Energy => ENERGY_UNITS,
            UnitCategory::Power => POWER_UNITS,
            UnitCategory::Pressure => PRESSURE_UNITS,
        }
    }

    pub fn default_units(self) -> (Unit, Unit) {
        match self {
            UnitCategory::Length => (Unit::Centimeter, Unit::Inch),
            UnitCategory::Mass => (Unit::Kilogram, Unit::Pound),
            UnitCategory::Temperature => (Unit::Celsius, Unit::Fahrenheit),
            UnitCategory::Volume => (Unit::Milliliter, Unit::TeaspoonUs),
            UnitCategory::Area => (Unit::SquareMeter, Unit::SquareFoot),
            UnitCategory::Speed => (Unit::KilometerPerHour, Unit::MilePerHour),
            UnitCategory::Time => (Unit::Hour, Unit::Minute),
            UnitCategory::Data => (Unit::Gigabyte, Unit::Megabyte),
            UnitCategory::Angle => (Unit::Degree, Unit::Radian),
            UnitCategory::Energy => (Unit::Joule, Unit::Kilocalorie),
            UnitCategory::Power => (Unit::Kilowatt, Unit::Horsepower),
            UnitCategory::Pressure => (Unit::Atmosphere, Unit::Bar),
        }
    }

    pub fn supports_negative(self) -> bool {
        matches!(
            self,
            UnitCategory::Temperature | UnitCategory::Power | UnitCategory::Angle
        )
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Length => "length",
            Self::Mass => "mass",
            Self::Temperature => "temperature",
            Self::Volume => "volume",
            Self::Area => "area",
            Self::Speed => "speed",
            Self::Time => "time",
            Self::Data => "data",
            Self::Angle => "angle",
            Self::Energy => "energy",
            Self::Power => "power",
            Self::Pressure => "pressure",
        }
    }

    pub fn parse(value: &str) -> Result<Self, String> {
        Self::ALL
            .iter()
            .copied()
            .find(|category| category.as_str() == value)
            .ok_or_else(|| {
                format!(
                    "invalid converter category '{value}': expected volume, length, mass, temperature, energy, area, speed, time, power, data, pressure or angle"
                )
            })
    }

    pub fn from_name(name: &str) -> Result<Self, UnitError> {
        let trimmed = name.trim();
        Self::ALL
            .iter()
            .copied()
            .find(|category| {
                category.label().eq_ignore_ascii_case(trimmed)
                    || (category == &UnitCategory::Mass && trimmed.eq_ignore_ascii_case("mass"))
            })
            .ok_or_else(|| UnitError::UnknownCategory(trimmed.to_string()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnitError {
    UnknownCategory(String),
    UnknownUnit {
        category: UnitCategory,
        name: String,
    },
    UnitNotInCategory {
        category: UnitCategory,
        unit: Unit,
    },
    IncompatibleUnits {
        from: Unit,
        to: Unit,
    },
    Overflow,
}

impl fmt::Display for UnitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnitError::UnknownCategory(name) => write!(f, "unknown unit category: {name}"),
            UnitError::UnknownUnit { category, name } => {
                write!(f, "unknown unit '{name}' for category {}", category.label())
            }
            UnitError::UnitNotInCategory { category, unit } => write!(
                f,
                "unit {} does not belong to category {}",
                unit.label(),
                category.label()
            ),
            UnitError::IncompatibleUnits { from, to } => write!(
                f,
                "cannot convert between {} and {}",
                from.label(),
                to.label()
            ),
            UnitError::Overflow => write!(f, "conversion overflowed"),
        }
    }
}

impl std::error::Error for UnitError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitConverter {
    category: UnitCategory,
    from_unit: Unit,
    to_unit: Unit,
}

impl Default for UnitConverter {
    fn default() -> Self {
        Self::new(UnitCategory::Volume)
    }
}

impl UnitConverter {
    pub fn new(category: UnitCategory) -> Self {
        let (from_unit, to_unit) = category.default_units();
        Self {
            category,
            from_unit,
            to_unit,
        }
    }

    pub fn with_units(from: Unit, to: Unit) -> Result<Self, UnitError> {
        if from.category() != to.category() {
            return Err(UnitError::IncompatibleUnits { from, to });
        }
        Ok(Self {
            category: from.category(),
            from_unit: from,
            to_unit: to,
        })
    }

    pub fn category(&self) -> UnitCategory {
        self.category
    }

    pub fn supports_negative(&self) -> bool {
        self.category.supports_negative()
    }

    pub fn set_category(&mut self, category: UnitCategory) {
        if category != self.category {
            *self = Self::new(category);
        }
    }

    pub fn from_unit(&self) -> Unit {
        self.from_unit
    }

    pub fn to_unit(&self) -> Unit {
        self.to_unit
    }

    pub fn set_from_unit(&mut self, unit: Unit) -> Result<(), UnitError> {
        self.ensure_category(unit)?;
        self.from_unit = unit;
        Ok(())
    }

    pub fn set_to_unit(&mut self, unit: Unit) -> Result<(), UnitError> {
        self.ensure_category(unit)?;
        self.to_unit = unit;
        Ok(())
    }

    pub fn set_units(&mut self, from: Unit, to: Unit) -> Result<(), UnitError> {
        self.ensure_category(from)?;
        self.ensure_category(to)?;
        self.from_unit = from;
        self.to_unit = to;
        Ok(())
    }

    pub fn swap(&mut self) {
        std::mem::swap(&mut self.from_unit, &mut self.to_unit);
    }

    pub fn convert(&self, value: Decimal) -> Result<Decimal, UnitError> {
        self.ensure_category(self.from_unit)?;
        self.ensure_category(self.to_unit)?;
        if self.from_unit.category() != self.to_unit.category() {
            return Err(UnitError::IncompatibleUnits {
                from: self.from_unit,
                to: self.to_unit,
            });
        }
        if self.category == UnitCategory::Temperature {
            convert_temperature(value, self.from_unit, self.to_unit)
        } else {
            convert_factor(value, self.from_unit, self.to_unit)
        }
    }

    pub fn convert_formatted(
        &self,
        value: Decimal,
        format: FormatOptions,
    ) -> Result<String, UnitError> {
        self.convert(value)
            .map(|converted| format_decimal(converted, format))
    }

    fn ensure_category(&self, unit: Unit) -> Result<(), UnitError> {
        if unit.category() != self.category {
            return Err(UnitError::UnitNotInCategory {
                category: self.category,
                unit,
            });
        }
        Ok(())
    }
}
