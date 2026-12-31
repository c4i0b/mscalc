use super::{Unit, UnitCategory, UnitConverter, about_equal_to, about_equal_to_with};
use crate::i18n::{Language, format_options};
use rust_decimal::Decimal;
use std::str::FromStr;

fn dec(text: &str) -> Decimal {
    Decimal::from_str(text).unwrap()
}

fn convert(from: Unit, to: Unit, value: &str) -> Decimal {
    UnitConverter::with_units(from, to)
        .unwrap()
        .convert(dec(value))
        .unwrap()
}

fn assert_close(actual: Decimal, expected: &str) {
    let expected = dec(expected);
    let tolerance = dec("0.00000001");
    let difference = (actual - expected).abs();
    assert!(
        difference <= tolerance,
        "expected {expected}, got {actual} (difference {difference})"
    );
}

#[test]
fn official_category_order_defaults_and_negative_support() {
    assert_eq!(
        UnitCategory::ALL[0],
        UnitCategory::Volume,
        "US default category is Volume"
    );
    assert_eq!(
        UnitCategory::ALL.map(UnitCategory::label),
        [
            "Volume",
            "Length",
            "Weight and mass",
            "Temperature",
            "Energy",
            "Area",
            "Speed",
            "Time",
            "Power",
            "Data",
            "Pressure",
            "Angle",
        ]
    );
    for (category, from, to) in [
        (UnitCategory::Volume, Unit::Milliliter, Unit::TeaspoonUs),
        (UnitCategory::Length, Unit::Centimeter, Unit::Inch),
        (UnitCategory::Mass, Unit::Kilogram, Unit::Pound),
        (UnitCategory::Temperature, Unit::Celsius, Unit::Fahrenheit),
        (UnitCategory::Energy, Unit::Joule, Unit::Kilocalorie),
        (UnitCategory::Area, Unit::SquareMeter, Unit::SquareFoot),
        (
            UnitCategory::Speed,
            Unit::KilometerPerHour,
            Unit::MilePerHour,
        ),
        (UnitCategory::Time, Unit::Hour, Unit::Minute),
        (UnitCategory::Power, Unit::Kilowatt, Unit::Horsepower),
        (UnitCategory::Data, Unit::Gigabyte, Unit::Megabyte),
        (UnitCategory::Pressure, Unit::Atmosphere, Unit::Bar),
        (UnitCategory::Angle, Unit::Degree, Unit::Radian),
    ] {
        let converter = UnitConverter::new(category);
        assert_eq!((converter.from_unit(), converter.to_unit()), (from, to));
    }
    let default = UnitConverter::default();
    assert_eq!(default.category(), UnitCategory::Volume);
    assert_eq!(default.from_unit(), Unit::Milliliter);
    assert_eq!(default.to_unit(), Unit::TeaspoonUs);
    for category in UnitCategory::ALL {
        assert_eq!(
            category.supports_negative(),
            matches!(
                category,
                UnitCategory::Temperature | UnitCategory::Power | UnitCategory::Angle
            ),
            "{category:?}"
        );
    }
    assert_eq!(UnitCategory::from_name("mass").unwrap(), UnitCategory::Mass);
}

#[test]
fn angle_conversions_use_official_rounded_constants() {
    assert_eq!(convert(Unit::Degree, Unit::Gradian, "90"), dec("100"));
    assert_eq!(convert(Unit::Gradian, Unit::Degree, "100"), dec("90"));
    assert_close(
        convert(Unit::Radian, Unit::Degree, "1"),
        "57.29577951308233",
    );
    assert_close(
        convert(Unit::Degree, Unit::Radian, "180"),
        "3.141592653589793",
    );
    assert_close(
        convert(Unit::Gradian, Unit::Radian, "200"),
        "3.141592653589793",
    );
    assert_close(
        convert(Unit::Radian, Unit::Gradian, "1"),
        "63.66197723675814",
    );
}

#[test]
fn energy_and_power_conversions_use_official_rounded_constants() {
    assert_eq!(convert(Unit::Kilojoule, Unit::Joule, "1"), dec("1000"));
    assert_eq!(convert(Unit::Calorie, Unit::Joule, "1"), dec("4.184"));
    assert_eq!(convert(Unit::Kilocalorie, Unit::Calorie, "1"), dec("1000"));
    assert_eq!(convert(Unit::WattHour, Unit::Joule, "1"), dec("3600"));
    assert_eq!(
        convert(Unit::KilowattHour, Unit::WattHour, "1"),
        dec("1000")
    );
    assert_eq!(convert(Unit::Btu, Unit::Joule, "1"), dec("1055.056"));
    assert_eq!(
        convert(Unit::FootPound, Unit::Joule, "1"),
        dec("1.3558179483314")
    );
    assert_eq!(
        convert(Unit::Electronvolt, Unit::Joule, "1"),
        dec("0.0000000000000000001602176565")
    );

    assert_eq!(convert(Unit::Kilowatt, Unit::Watt, "1"), dec("1000"));
    assert_eq!(
        convert(Unit::Horsepower, Unit::Watt, "1"),
        dec("745.69987158227022")
    );
    assert_eq!(
        convert(Unit::Horsepower, Unit::Kilowatt, "1"),
        dec("0.74569987158227022")
    );
    assert_close(
        convert(Unit::Kilowatt, Unit::Horsepower, "1"),
        "1.3410220895950279",
    );
    assert_close(
        convert(Unit::BtuPerHour, Unit::Watt, "1"),
        "0.2930711111111111",
    );
    assert_close(
        convert(Unit::Watt, Unit::BtuPerHour, "1"),
        "3.412141156488376",
    );
    assert_eq!(
        convert(Unit::BtuPerMinute, Unit::Watt, "1"),
        dec("17.58426666666667")
    );
    assert_eq!(
        convert(Unit::FootPoundPerMinute, Unit::Watt, "1"),
        dec("0.0225969658055233")
    );
}

#[test]
fn pressure_conversions_use_official_rounded_constants() {
    assert_close(convert(Unit::Kilopascal, Unit::Pascal, "1"), "1000");
    assert_close(convert(Unit::Bar, Unit::Kilopascal, "100"), "10000");
    assert_close(convert(Unit::Atmosphere, Unit::Pascal, "1"), "101325");
    assert_close(convert(Unit::Atmosphere, Unit::Bar, "1"), "1.01325");
    assert_close(convert(Unit::Psi, Unit::Pascal, "1"), "6894.757");
    assert_close(
        convert(Unit::Atmosphere, Unit::Psi, "1"),
        "14.695949400392203",
    );
    assert_close(convert(Unit::Bar, Unit::Psi, "1"), "14.503774389728303");
    assert_close(
        convert(
            Unit::MillimeterOfMercury,
            Unit::Atmosphere,
            "760.1275318829968",
        ),
        "1",
    );
}

#[test]
fn new_catalog_units_convert_with_official_constants() {
    assert_eq!(
        convert(Unit::Angstrom, Unit::Meter, "1"),
        dec("0.0000000001")
    );
    assert_eq!(
        convert(Unit::Nanometer, Unit::Meter, "1"),
        dec("0.000000001")
    );
    assert_eq!(convert(Unit::Micron, Unit::Meter, "1"), dec("0.000001"));
    assert_eq!(convert(Unit::Carat, Unit::Kilogram, "1"), dec("0.0002"));
    assert_eq!(
        convert(Unit::LongTon, Unit::Kilogram, "1"),
        dec("1016.0469088")
    );
    assert_eq!(
        convert(Unit::ShortTon, Unit::Kilogram, "1"),
        dec("907.18474")
    );
    assert_eq!(convert(Unit::Year, Unit::Second, "1"), dec("31557600"));
    assert_eq!(
        convert(Unit::Microsecond, Unit::Second, "1"),
        dec("0.000001")
    );
    assert_eq!(
        convert(Unit::CentimeterPerSecond, Unit::MeterPerSecond, "1"),
        dec("0.01")
    );
    assert_eq!(convert(Unit::Mach, Unit::MeterPerSecond, "1"), dec("340.3"));
    assert_eq!(
        convert(Unit::MilePerHour, Unit::MeterPerSecond, "60"),
        dec("26.82")
    );
    assert_eq!(
        convert(Unit::Knot, Unit::KilometerPerHour, "1"),
        dec("1.85184")
    );
    assert_eq!(
        convert(Unit::CubicInch, Unit::CubicCentimeter, "1"),
        dec("16.387064")
    );
    assert_eq!(convert(Unit::GallonUk, Unit::Liter, "1"), dec("4.54609"));
    assert_eq!(convert(Unit::PintUk, Unit::Liter, "1"), dec("0.56826125"));
    assert_eq!(
        convert(Unit::SquareMillimeter, Unit::SquareMeter, "1"),
        dec("0.000001")
    );
    assert_eq!(convert(Unit::Nibble, Unit::Bit, "1"), dec("4"));
    assert_eq!(convert(Unit::Yottabyte, Unit::Zettabyte, "1"), dec("1000"));
    assert_close(
        convert(Unit::Yobibyte, Unit::Yottabyte, "1"),
        "1.208925819614629174706176",
    );
}

#[test]
fn about_equal_to_suggests_rounded_nearby_units_in_stable_order() {
    let converter = UnitConverter::with_units(Unit::Milliliter, Unit::TeaspoonUs).unwrap();
    let suggestions = about_equal_to(&converter, Unit::Milliliter, dec("1"));
    assert_eq!(
        suggestions,
        vec![
            (Unit::CubicCentimeter, "1".to_string()),
            (Unit::TeaspoonUk, "0.169".to_string()),
        ]
    );
    let temp = UnitConverter::with_units(Unit::Celsius, Unit::Fahrenheit).unwrap();
    assert_eq!(
        about_equal_to(&temp, Unit::Celsius, dec("-40")),
        vec![(Unit::Kelvin, "233".to_string())]
    );
    assert!(about_equal_to(&converter, Unit::Milliliter, dec("0")).is_empty());
    assert_eq!(
        about_equal_to_with(
            &converter,
            Unit::Milliliter,
            dec("1"),
            format_options(Language::PtBr)
        ),
        vec![
            (Unit::CubicCentimeter, "1".to_string()),
            (Unit::TeaspoonUk, "0,169".to_string()),
        ]
    );
}

#[test]
fn new_catalog_units_cover_remaining_official_constants() {
    assert_eq!(
        convert(Unit::TablespoonUk, Unit::Milliliter, "1"),
        dec("17.7581640625")
    );
    assert_eq!(
        convert(Unit::FluidOunceUk, Unit::Milliliter, "1"),
        dec("28.4130625")
    );
    assert_eq!(convert(Unit::QuartUk, Unit::Liter, "1"), dec("1.1365225"));
    assert_eq!(convert(Unit::CubicFoot, Unit::CubicInch, "1"), dec("1728"));
    assert_eq!(convert(Unit::CubicYard, Unit::CubicFoot, "1"), dec("27"));
    assert_eq!(convert(Unit::SquareYard, Unit::SquareFoot, "1"), dec("9"));
    assert_eq!(convert(Unit::SquareMile, Unit::Acre, "1"), dec("640"));
    assert_eq!(
        convert(Unit::FootPerSecond, Unit::MeterPerSecond, "1"),
        dec("0.3048")
    );
    assert_eq!(
        convert(Unit::Millisecond, Unit::Microsecond, "1"),
        dec("1000")
    );
    assert_close(convert(Unit::BtuPerMinute, Unit::BtuPerHour, "1"), "60");
    assert_eq!(convert(Unit::Exabyte, Unit::Petabyte, "1"), dec("1000"));
    assert_eq!(convert(Unit::Zebibyte, Unit::Exbibyte, "1"), dec("1024"));
}
