use super::{UnitCategory, UnitError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Unit {
    // Length
    Angstrom,
    Nanometer,
    Micron,
    Millimeter,
    Centimeter,
    Meter,
    Kilometer,
    Inch,
    Foot,
    Yard,
    Mile,
    NauticalMile,
    // Weight and mass
    Carat,
    Milligram,
    Centigram,
    Decigram,
    Gram,
    Decagram,
    Hectogram,
    Kilogram,
    MetricTon,
    Ounce,
    Pound,
    Stone,
    ShortTon,
    LongTon,
    // Temperature
    Celsius,
    Fahrenheit,
    Kelvin,
    // Volume
    Milliliter,
    CubicCentimeter,
    Liter,
    CubicMeter,
    TeaspoonUs,
    TablespoonUs,
    FluidOunceUs,
    CupUs,
    PintUs,
    QuartUs,
    GallonUs,
    CubicInch,
    CubicFoot,
    CubicYard,
    TeaspoonUk,
    TablespoonUk,
    FluidOunceUk,
    PintUk,
    QuartUk,
    GallonUk,
    // Area
    SquareMillimeter,
    SquareCentimeter,
    SquareMeter,
    Hectare,
    SquareKilometer,
    SquareInch,
    SquareFoot,
    SquareYard,
    Acre,
    SquareMile,
    // Speed
    CentimeterPerSecond,
    MeterPerSecond,
    KilometerPerHour,
    FootPerSecond,
    MilePerHour,
    Knot,
    Mach,
    // Time
    Microsecond,
    Millisecond,
    Second,
    Minute,
    Hour,
    Day,
    Week,
    Year,
    // Power
    Watt,
    Kilowatt,
    Horsepower,
    FootPoundPerMinute,
    BtuPerMinute,
    BtuPerHour,
    // Data
    Bit,
    Nibble,
    Byte,
    Kilobyte,
    Kibibyte,
    Megabyte,
    Mebibyte,
    Gigabyte,
    Gibibyte,
    Terabyte,
    Tebibyte,
    Petabyte,
    Pebibyte,
    Exabyte,
    Exbibyte,
    Zettabyte,
    Zebibyte,
    Yottabyte,
    Yobibyte,
    // Pressure
    Atmosphere,
    Bar,
    Kilopascal,
    MillimeterOfMercury,
    Pascal,
    Psi,
    // Angle
    Degree,
    Radian,
    Gradian,
    // Energy
    Electronvolt,
    Joule,
    Kilojoule,
    Calorie,
    Kilocalorie,
    FootPound,
    Btu,
    WattHour,
    KilowattHour,
}

pub(super) const LENGTH_UNITS: &[Unit] = &[
    Unit::Angstrom,
    Unit::Nanometer,
    Unit::Micron,
    Unit::Millimeter,
    Unit::Centimeter,
    Unit::Meter,
    Unit::Kilometer,
    Unit::Inch,
    Unit::Foot,
    Unit::Yard,
    Unit::Mile,
    Unit::NauticalMile,
];

pub(super) const MASS_UNITS: &[Unit] = &[
    Unit::Carat,
    Unit::Milligram,
    Unit::Centigram,
    Unit::Decigram,
    Unit::Gram,
    Unit::Decagram,
    Unit::Hectogram,
    Unit::Kilogram,
    Unit::MetricTon,
    Unit::Ounce,
    Unit::Pound,
    Unit::Stone,
    Unit::ShortTon,
    Unit::LongTon,
];

pub(super) const TEMPERATURE_UNITS: &[Unit] = &[Unit::Celsius, Unit::Fahrenheit, Unit::Kelvin];

pub(super) const VOLUME_UNITS: &[Unit] = &[
    Unit::Milliliter,
    Unit::CubicCentimeter,
    Unit::Liter,
    Unit::CubicMeter,
    Unit::TeaspoonUs,
    Unit::TablespoonUs,
    Unit::FluidOunceUs,
    Unit::CupUs,
    Unit::PintUs,
    Unit::QuartUs,
    Unit::GallonUs,
    Unit::CubicInch,
    Unit::CubicFoot,
    Unit::CubicYard,
    Unit::TeaspoonUk,
    Unit::TablespoonUk,
    Unit::FluidOunceUk,
    Unit::PintUk,
    Unit::QuartUk,
    Unit::GallonUk,
];

pub(super) const AREA_UNITS: &[Unit] = &[
    Unit::SquareMillimeter,
    Unit::SquareCentimeter,
    Unit::SquareMeter,
    Unit::Hectare,
    Unit::SquareKilometer,
    Unit::SquareInch,
    Unit::SquareFoot,
    Unit::SquareYard,
    Unit::Acre,
    Unit::SquareMile,
];

pub(super) const SPEED_UNITS: &[Unit] = &[
    Unit::CentimeterPerSecond,
    Unit::MeterPerSecond,
    Unit::KilometerPerHour,
    Unit::FootPerSecond,
    Unit::MilePerHour,
    Unit::Knot,
    Unit::Mach,
];

pub(super) const TIME_UNITS: &[Unit] = &[
    Unit::Microsecond,
    Unit::Millisecond,
    Unit::Second,
    Unit::Minute,
    Unit::Hour,
    Unit::Day,
    Unit::Week,
    Unit::Year,
];

pub(super) const POWER_UNITS: &[Unit] = &[
    Unit::Watt,
    Unit::Kilowatt,
    Unit::Horsepower,
    Unit::FootPoundPerMinute,
    Unit::BtuPerMinute,
    Unit::BtuPerHour,
];

pub(super) const DATA_UNITS: &[Unit] = &[
    Unit::Bit,
    Unit::Nibble,
    Unit::Byte,
    Unit::Kilobyte,
    Unit::Kibibyte,
    Unit::Megabyte,
    Unit::Mebibyte,
    Unit::Gigabyte,
    Unit::Gibibyte,
    Unit::Terabyte,
    Unit::Tebibyte,
    Unit::Petabyte,
    Unit::Pebibyte,
    Unit::Exabyte,
    Unit::Exbibyte,
    Unit::Zettabyte,
    Unit::Zebibyte,
    Unit::Yottabyte,
    Unit::Yobibyte,
];

pub(super) const PRESSURE_UNITS: &[Unit] = &[
    Unit::Atmosphere,
    Unit::Bar,
    Unit::Kilopascal,
    Unit::MillimeterOfMercury,
    Unit::Pascal,
    Unit::Psi,
];

pub(super) const ANGLE_UNITS: &[Unit] = &[Unit::Degree, Unit::Radian, Unit::Gradian];

pub(super) const ENERGY_UNITS: &[Unit] = &[
    Unit::Electronvolt,
    Unit::Joule,
    Unit::Kilojoule,
    Unit::Calorie,
    Unit::Kilocalorie,
    Unit::FootPound,
    Unit::Btu,
    Unit::WattHour,
    Unit::KilowattHour,
];

impl Unit {
    pub fn category(self) -> UnitCategory {
        use Unit::*;
        match self {
            Angstrom | Nanometer | Micron | Millimeter | Centimeter | Meter | Kilometer | Inch
            | Foot | Yard | Mile | NauticalMile => UnitCategory::Length,
            Carat | Milligram | Centigram | Decigram | Gram | Decagram | Hectogram | Kilogram
            | MetricTon | Ounce | Pound | Stone | ShortTon | LongTon => UnitCategory::Mass,
            Celsius | Fahrenheit | Kelvin => UnitCategory::Temperature,
            Milliliter | CubicCentimeter | Liter | CubicMeter | TeaspoonUs | TablespoonUs
            | FluidOunceUs | CupUs | PintUs | QuartUs | GallonUs | CubicInch | CubicFoot
            | CubicYard | TeaspoonUk | TablespoonUk | FluidOunceUk | PintUk | QuartUk
            | GallonUk => UnitCategory::Volume,
            SquareMillimeter | SquareCentimeter | SquareMeter | Hectare | SquareKilometer
            | SquareInch | SquareFoot | SquareYard | Acre | SquareMile => UnitCategory::Area,
            CentimeterPerSecond | MeterPerSecond | KilometerPerHour | FootPerSecond
            | MilePerHour | Knot | Mach => UnitCategory::Speed,
            Microsecond | Millisecond | Second | Minute | Hour | Day | Week | Year => {
                UnitCategory::Time
            }
            Watt | Kilowatt | Horsepower | FootPoundPerMinute | BtuPerMinute | BtuPerHour => {
                UnitCategory::Power
            }
            Bit | Nibble | Byte | Kilobyte | Kibibyte | Megabyte | Mebibyte | Gigabyte
            | Gibibyte | Terabyte | Tebibyte | Petabyte | Pebibyte | Exabyte | Exbibyte
            | Zettabyte | Zebibyte | Yottabyte | Yobibyte => UnitCategory::Data,
            Atmosphere | Bar | Kilopascal | MillimeterOfMercury | Pascal | Psi => {
                UnitCategory::Pressure
            }
            Degree | Radian | Gradian => UnitCategory::Angle,
            Electronvolt | Joule | Kilojoule | Calorie | Kilocalorie | FootPound | Btu
            | WattHour | KilowattHour => UnitCategory::Energy,
        }
    }

    pub fn from_name(category: UnitCategory, name: &str) -> Result<Self, UnitError> {
        let trimmed = name.trim();
        category
            .units()
            .iter()
            .copied()
            .find(|unit| {
                unit.label().eq_ignore_ascii_case(trimmed)
                    || unit.symbol().eq_ignore_ascii_case(trimmed)
            })
            .ok_or_else(|| UnitError::UnknownUnit {
                category,
                name: trimmed.to_string(),
            })
    }
}
