use std::str::FromStr;

use super::{Unit, UnitError};
use rust_decimal::Decimal;

#[derive(Debug, Clone, Copy)]
struct Ratio {
    numerator: i128,
    denominator: i128,
}

fn ratio(unit: Unit) -> Option<Ratio> {
    use Unit::*;
    let (numerator, denominator) = match unit {
        // Length, base meter.
        Angstrom => (1, 10_000_000_000),
        Nanometer => (1, 1_000_000_000),
        Micron => (1, 1_000_000),
        Millimeter => (1, 1_000),
        Centimeter => (1, 100),
        Meter => (1, 1),
        Kilometer => (1_000, 1),
        Inch => (254, 10_000),
        Foot => (3_048, 10_000),
        Yard => (9_144, 10_000),
        Mile => (1_609_344, 1_000),
        NauticalMile => (1_852, 1),
        // Weight and mass, base kilogram.
        Carat => (1, 5_000),
        Milligram => (1, 1_000_000),
        Centigram => (1, 100_000),
        Decigram => (1, 10_000),
        Gram => (1, 1_000),
        Decagram => (1, 100),
        Hectogram => (1, 10),
        Kilogram => (1, 1),
        MetricTon => (1_000, 1),
        Ounce => (28_349_523_125, 1_000_000_000_000),
        Pound => (45_359_237, 100_000_000),
        Stone => (635_029_318, 100_000_000),
        ShortTon => (90_718_474, 100_000),
        LongTon => (10_160_469_088, 10_000_000),
        // Volume, base liter.
        Milliliter => (1, 1_000),
        CubicCentimeter => (1, 1_000),
        Liter => (1, 1),
        CubicMeter => (1_000, 1),
        TeaspoonUs => (492_892_159_375, 100_000_000_000_000),
        TablespoonUs => (1_478_676_478_125, 100_000_000_000_000),
        FluidOunceUs => (295_735_295_625, 10_000_000_000_000),
        CupUs => (2_365_882_365, 10_000_000_000),
        PintUs => (473_176_473, 1_000_000_000),
        QuartUs => (946_352_946, 1_000_000_000),
        GallonUs => (3_785_411_784, 1_000_000_000),
        CubicInch => (16_387_064, 1_000_000_000),
        CubicFoot => (28_316_846_592, 1_000_000_000),
        CubicYard => (764_554_857_984, 1_000_000_000),
        TeaspoonUk => (5_919_388_020_833_333, 1_000_000_000_000_000_000),
        TablespoonUk => (177_581_640_625, 10_000_000_000_000),
        FluidOunceUk => (284_130_625, 10_000_000_000),
        PintUk => (56_826_125, 100_000_000),
        QuartUk => (11_365_225, 10_000_000),
        GallonUk => (454_609, 100_000),
        // Area, base square meter.
        SquareMillimeter => (1, 1_000_000),
        SquareCentimeter => (1, 10_000),
        SquareMeter => (1, 1),
        Hectare => (10_000, 1),
        SquareKilometer => (1_000_000, 1),
        SquareInch => (64_516, 100_000_000),
        SquareFoot => (9_290_304, 100_000_000),
        SquareYard => (83_612_736, 100_000_000),
        Acre => (40_468_564_224, 10_000_000),
        SquareMile => (2_589_988_110_336, 1_000_000),
        // Speed, base meter per second; official rounded Windows factors.
        CentimeterPerSecond => (1, 100),
        MeterPerSecond => (1, 1),
        KilometerPerHour => (5, 18),
        FootPerSecond => (3_048, 10_000),
        MilePerHour => (447, 1_000),
        Knot => (643, 1_250),
        Mach => (3_403, 10),
        // Time, base second.
        Microsecond => (1, 1_000_000),
        Millisecond => (1, 1_000),
        Second => (1, 1),
        Minute => (60, 1),
        Hour => (3_600, 1),
        Day => (86_400, 1),
        Week => (604_800, 1),
        Year => (31_557_600, 1),
        // Power, base watt.
        Watt => (1, 1),
        Kilowatt => (1_000, 1),
        Horsepower => (74_569_987_158_227_022, 100_000_000_000_000),
        FootPoundPerMinute => (225_969_658_055_233, 10_000_000_000_000_000),
        BtuPerMinute => (1_758_426_666_666_667, 100_000_000_000_000),
        BtuPerHour => (65_941, 225_000),
        // Data, base byte.
        Bit => (1, 8),
        Nibble => (1, 2),
        Byte => (1, 1),
        Kilobyte => (1_000, 1),
        Kibibyte => (1_024, 1),
        Megabyte => (1_000_000, 1),
        Mebibyte => (1_048_576, 1),
        Gigabyte => (1_000_000_000, 1),
        Gibibyte => (1_073_741_824, 1),
        Terabyte => (1_000_000_000_000, 1),
        Tebibyte => (1_099_511_627_776, 1),
        Petabyte => (1_000_000_000_000_000, 1),
        Pebibyte => (1_125_899_906_842_624, 1),
        Exabyte => (1_000_000_000_000_000_000, 1),
        Exbibyte => (1_152_921_504_606_846_976, 1),
        Zettabyte => (1_000_000_000_000_000_000_000, 1),
        Zebibyte => (1_180_591_620_717_411_303_424, 1),
        Yottabyte => (1_000_000_000_000_000_000_000_000, 1),
        Yobibyte => (1_208_925_819_614_629_174_706_176, 1),
        // Pressure, base atmosphere; official rounded Windows factors.
        Atmosphere => (1, 1),
        Bar => (9_869_232_667_160_128, 10_000_000_000_000_000),
        Kilopascal => (98_692_326_671_601, 10_000_000_000_000_000),
        MillimeterOfMercury => (13_155_687_145_324, 10_000_000_000_000_000),
        Pascal => (9_869_232_667_160_128, 1_000_000_000_000_000_000_000),
        Psi => (68_045_961_016_531, 1_000_000_000_000_000),
        // Angle, base degree; official rounded Windows factors.
        Degree => (1, 1),
        Radian => (5_729_577_951_308_233, 100_000_000_000_000),
        Gradian => (9, 10),
        // Energy, base joule.
        Electronvolt => (1_602_176_565, 10_000_000_000_000_000_000_000_000_000),
        Joule => (1, 1),
        Kilojoule => (1_000, 1),
        Calorie => (4_184, 1_000),
        Kilocalorie => (4_184, 1),
        FootPound => (13_558_179_483_314, 10_000_000_000_000),
        Btu => (1_055_056, 1_000),
        WattHour => (3_600, 1),
        KilowattHour => (3_600_000, 1),
        Celsius | Fahrenheit | Kelvin => return None,
    };
    Some(Ratio {
        numerator,
        denominator,
    })
}

fn gcd(mut left: u128, mut right: u128) -> u128 {
    while right != 0 {
        let remainder = left % right;
        left = right;
        right = remainder;
    }
    left.max(1)
}

fn decimal(value: u128) -> Decimal {
    Decimal::from_str(&value.to_string()).expect("unit ratio fits decimal")
}

pub(super) fn convert_factor(value: Decimal, from: Unit, to: Unit) -> Result<Decimal, UnitError> {
    let incompatible = || UnitError::IncompatibleUnits { from, to };
    let from_ratio = ratio(from).ok_or_else(incompatible)?;
    let to_ratio = ratio(to).ok_or_else(incompatible)?;
    let (mut a, mut b) = (
        from_ratio.numerator.unsigned_abs(),
        from_ratio.denominator.unsigned_abs(),
    );
    let (mut c, mut d) = (
        to_ratio.numerator.unsigned_abs(),
        to_ratio.denominator.unsigned_abs(),
    );
    let from_common = gcd(a, c);
    a /= from_common;
    c /= from_common;
    let to_common = gcd(b, d);
    b /= to_common;
    d /= to_common;
    let numerator = decimal(a)
        .checked_mul(decimal(d))
        .ok_or(UnitError::Overflow)?;
    let denominator = decimal(b)
        .checked_mul(decimal(c))
        .ok_or(UnitError::Overflow)?;
    if let Some(product) = value.checked_mul(numerator) {
        product.checked_div(denominator).ok_or(UnitError::Overflow)
    } else {
        value
            .checked_div(denominator)
            .ok_or(UnitError::Overflow)?
            .checked_mul(numerator)
            .ok_or(UnitError::Overflow)
    }
}

pub(super) fn convert_temperature(
    value: Decimal,
    from: Unit,
    to: Unit,
) -> Result<Decimal, UnitError> {
    if from == to {
        return Ok(value);
    }
    let celsius = match from {
        Unit::Celsius => value,
        Unit::Fahrenheit => value
            .checked_sub(Decimal::from(32))
            .ok_or(UnitError::Overflow)?
            .checked_mul(Decimal::from(5))
            .ok_or(UnitError::Overflow)?
            .checked_div(Decimal::from(9))
            .ok_or(UnitError::Overflow)?,
        Unit::Kelvin => value
            .checked_sub(Decimal::new(27_315, 2))
            .ok_or(UnitError::Overflow)?,
        _ => return Err(UnitError::IncompatibleUnits { from, to }),
    };
    match to {
        Unit::Celsius => Ok(celsius),
        Unit::Fahrenheit => celsius
            .checked_mul(Decimal::from(9))
            .ok_or(UnitError::Overflow)?
            .checked_div(Decimal::from(5))
            .ok_or(UnitError::Overflow)?
            .checked_add(Decimal::from(32))
            .ok_or(UnitError::Overflow),
        Unit::Kelvin => celsius
            .checked_add(Decimal::new(27_315, 2))
            .ok_or(UnitError::Overflow),
        _ => Err(UnitError::IncompatibleUnits { from, to }),
    }
}
