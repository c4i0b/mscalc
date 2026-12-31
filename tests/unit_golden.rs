use mscalc::calc::format::FormatOptions;
use mscalc::calc::{Unit, UnitCategory, UnitConverter, UnitError};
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
    let tolerance = dec("0.0000000001");
    let difference = (actual - expected).abs();
    assert!(
        difference <= tolerance,
        "expected {expected}, got {actual} (difference {difference})"
    );
}

#[test]
fn length_conversions() {
    assert_eq!(convert(Unit::Mile, Unit::Kilometer, "1"), dec("1.609344"));
    assert_eq!(convert(Unit::Inch, Unit::Centimeter, "1"), dec("2.54"));
    assert_eq!(convert(Unit::Kilometer, Unit::Meter, "0.5"), dec("500"));
    assert_eq!(convert(Unit::Yard, Unit::Foot, "1"), dec("3"));
    assert_eq!(convert(Unit::NauticalMile, Unit::Meter, "1"), dec("1852"));
    assert_close(
        convert(Unit::Kilometer, Unit::Mile, "5"),
        "3.1068559611866697",
    );
}

#[test]
fn mass_conversions() {
    assert_eq!(convert(Unit::Pound, Unit::Kilogram, "1"), dec("0.45359237"));
    assert_eq!(convert(Unit::Ounce, Unit::Gram, "1"), dec("28.349523125"));
    assert_eq!(convert(Unit::Stone, Unit::Pound, "1"), dec("14"));
    assert_eq!(convert(Unit::MetricTon, Unit::Kilogram, "1"), dec("1000"));
    assert_close(
        convert(Unit::Kilogram, Unit::Pound, "1"),
        "2.2046226218487758",
    );
}

#[test]
fn temperature_conversions_are_affine() {
    assert_eq!(convert(Unit::Celsius, Unit::Fahrenheit, "0"), dec("32"));
    assert_eq!(convert(Unit::Celsius, Unit::Fahrenheit, "100"), dec("212"));
    assert_eq!(convert(Unit::Fahrenheit, Unit::Celsius, "32"), dec("0"));
    assert_eq!(convert(Unit::Fahrenheit, Unit::Celsius, "212"), dec("100"));
    assert_eq!(convert(Unit::Celsius, Unit::Fahrenheit, "-40"), dec("-40"));
    assert_eq!(convert(Unit::Celsius, Unit::Kelvin, "0"), dec("273.15"));
    assert_eq!(convert(Unit::Kelvin, Unit::Celsius, "0"), dec("-273.15"));
    assert_eq!(convert(Unit::Celsius, Unit::Kelvin, "-273.15"), dec("0"));
    assert_eq!(convert(Unit::Fahrenheit, Unit::Celsius, "98.6"), dec("37"));
    assert_eq!(convert(Unit::Fahrenheit, Unit::Kelvin, "32"), dec("273.15"));
}

#[test]
fn volume_conversions() {
    assert_eq!(
        convert(Unit::GallonUs, Unit::Liter, "1"),
        dec("3.785411784")
    );
    assert_eq!(convert(Unit::CupUs, Unit::FluidOunceUs, "1"), dec("8"));
    assert_eq!(convert(Unit::CubicMeter, Unit::Liter, "1"), dec("1000"));
    assert_eq!(convert(Unit::Liter, Unit::Milliliter, "0.25"), dec("250"));
    assert_close(
        convert(Unit::Liter, Unit::GallonUs, "1"),
        "0.2641720523581484",
    );
}

#[test]
fn area_conversions() {
    assert_eq!(
        convert(Unit::Acre, Unit::SquareMeter, "1"),
        dec("4046.8564224")
    );
    assert_eq!(convert(Unit::SquareFoot, Unit::SquareInch, "1"), dec("144"));
    assert_eq!(
        convert(Unit::SquareKilometer, Unit::Hectare, "1"),
        dec("100")
    );
    assert_close(
        convert(Unit::SquareMeter, Unit::SquareFoot, "1"),
        "10.763910416709722",
    );
}

#[test]
fn speed_conversions() {
    assert_eq!(
        convert(Unit::MeterPerSecond, Unit::KilometerPerHour, "1"),
        dec("3.6")
    );
    assert_eq!(
        convert(Unit::MilePerHour, Unit::MeterPerSecond, "60"),
        dec("26.82")
    );
    assert_eq!(
        convert(Unit::Knot, Unit::KilometerPerHour, "1"),
        dec("1.85184")
    );
    assert_close(
        convert(Unit::KilometerPerHour, Unit::MilePerHour, "100"),
        "62.14267959234402",
    );
    assert_eq!(
        convert(Unit::CentimeterPerSecond, Unit::MeterPerSecond, "1"),
        dec("0.01")
    );
    assert_eq!(convert(Unit::Mach, Unit::MeterPerSecond, "1"), dec("340.3"));
}

#[test]
fn time_conversions() {
    assert_eq!(convert(Unit::Hour, Unit::Second, "1"), dec("3600"));
    assert_eq!(convert(Unit::Year, Unit::Day, "1"), dec("365.25"));
    assert_eq!(
        convert(Unit::Microsecond, Unit::Millisecond, "1"),
        dec("0.001")
    );
    assert_eq!(convert(Unit::Day, Unit::Hour, "1"), dec("24"));
    assert_eq!(convert(Unit::Week, Unit::Second, "1"), dec("604800"));
    assert_eq!(convert(Unit::Second, Unit::Millisecond, "1"), dec("1000"));
    assert_eq!(convert(Unit::Minute, Unit::Second, "90"), dec("5400"));
}

#[test]
fn data_conversions_distinguish_decimal_and_binary_prefixes() {
    assert_eq!(convert(Unit::Megabyte, Unit::Byte, "1"), dec("1000000"));
    assert_eq!(convert(Unit::Mebibyte, Unit::Byte, "1"), dec("1048576"));
    assert_eq!(
        convert(Unit::Megabyte, Unit::Mebibyte, "1"),
        dec("0.95367431640625")
    );
    assert_eq!(convert(Unit::Mebibyte, Unit::Kibibyte, "1"), dec("1024"));
    assert_eq!(convert(Unit::Byte, Unit::Bit, "1"), dec("8"));
    assert_eq!(
        convert(Unit::Kibibyte, Unit::Megabyte, "1000"),
        dec("1.024")
    );
    assert_eq!(convert(Unit::Nibble, Unit::Bit, "1"), dec("4"));
    assert_eq!(convert(Unit::Petabyte, Unit::Terabyte, "1"), dec("1000"));
    assert_close(
        convert(Unit::Yobibyte, Unit::Yottabyte, "1"),
        "1.208925819614629174706176",
    );
}

#[test]
fn round_trips_return_to_the_original_value() {
    let cases = [
        (Unit::Mile, Unit::Kilometer, "12.5"),
        (Unit::Pound, Unit::Kilogram, "7.25"),
        (Unit::Fahrenheit, Unit::Celsius, "-17.8"),
        (Unit::Kelvin, Unit::Fahrenheit, "310.15"),
        (Unit::GallonUs, Unit::Liter, "3.5"),
        (Unit::Acre, Unit::SquareMeter, "2.75"),
        (Unit::MilePerHour, Unit::KilometerPerHour, "55"),
        (Unit::Day, Unit::Second, "1.5"),
        (Unit::Mebibyte, Unit::Megabyte, "64"),
        (Unit::Degree, Unit::Radian, "37.5"),
        (Unit::Btu, Unit::Joule, "2.5"),
        (Unit::Horsepower, Unit::Kilowatt, "3"),
        (Unit::Psi, Unit::Atmosphere, "14.7"),
    ];
    let tolerance = dec("0.0000000001");
    for (from, to, text) in cases {
        let original = dec(text);
        let forward = convert(from, to, text);
        let back = convert(to, from, &forward.to_string());
        let difference = (back - original).abs();
        assert!(
            difference <= tolerance,
            "round trip {from:?} -> {to:?} for {text} produced {back}"
        );
    }
}

#[test]
fn zero_and_negative_values_follow_the_conversion() {
    for category in UnitCategory::ALL {
        let converter = UnitConverter::new(category);
        assert_eq!(converter.category(), category);
        if category == UnitCategory::Temperature {
            assert_eq!(converter.from_unit(), Unit::Celsius);
            assert_eq!(converter.to_unit(), Unit::Fahrenheit);
            assert_eq!(converter.convert(Decimal::ZERO).unwrap(), dec("32"));
        } else {
            assert_eq!(converter.convert(Decimal::ZERO).unwrap(), Decimal::ZERO);
        }
    }
    assert_eq!(convert(Unit::Meter, Unit::Centimeter, "-5"), dec("-500"));
    assert_close(
        convert(Unit::Fahrenheit, Unit::Celsius, "0"),
        "-17.777777777777778",
    );
    assert_eq!(
        convert(Unit::Celsius, Unit::Fahrenheit, "-100"),
        dec("-148")
    );
}

#[test]
fn parsing_labels_and_symbols_is_case_insensitive() {
    assert_eq!(
        UnitCategory::from_name(" length ").unwrap(),
        UnitCategory::Length
    );
    assert_eq!(UnitCategory::from_name("DATA").unwrap(), UnitCategory::Data);
    for (name, category) in [
        ("angle", UnitCategory::Angle),
        ("ENERGY", UnitCategory::Energy),
        ("Power", UnitCategory::Power),
        (" pressure ", UnitCategory::Pressure),
    ] {
        assert_eq!(UnitCategory::from_name(name).unwrap(), category);
        assert_eq!(UnitCategory::from_name(category.label()).unwrap(), category);
    }
    assert_eq!(
        Unit::from_name(UnitCategory::Length, "Kilometer").unwrap(),
        Unit::Kilometer
    );
    assert_eq!(
        Unit::from_name(UnitCategory::Length, "km").unwrap(),
        Unit::Kilometer
    );
    assert_eq!(
        Unit::from_name(UnitCategory::Temperature, "°f").unwrap(),
        Unit::Fahrenheit
    );
    assert_eq!(
        Unit::from_name(UnitCategory::Data, "mib").unwrap(),
        Unit::Mebibyte
    );
    assert_eq!(
        Unit::from_name(UnitCategory::Angle, "°").unwrap(),
        Unit::Degree
    );
    assert_eq!(
        Unit::from_name(UnitCategory::Energy, "BTU").unwrap(),
        Unit::Btu
    );
    assert_eq!(
        Unit::from_name(UnitCategory::Power, "horsepower").unwrap(),
        Unit::Horsepower
    );
    assert_eq!(
        Unit::from_name(UnitCategory::Pressure, "PSI").unwrap(),
        Unit::Psi
    );
    assert_eq!(
        Unit::from_name(UnitCategory::Pressure, "atm").unwrap(),
        Unit::Atmosphere
    );
}

#[test]
fn unknown_and_invalid_units_return_errors() {
    assert_eq!(
        UnitCategory::from_name("bogus"),
        Err(UnitError::UnknownCategory("bogus".to_string()))
    );
    assert_eq!(
        Unit::from_name(UnitCategory::Length, "Fahrenheit"),
        Err(UnitError::UnknownUnit {
            category: UnitCategory::Length,
            name: "Fahrenheit".to_string(),
        })
    );
    assert_eq!(
        Unit::from_name(UnitCategory::Length, " parsec "),
        Err(UnitError::UnknownUnit {
            category: UnitCategory::Length,
            name: "parsec".to_string(),
        })
    );
    assert_eq!(
        UnitConverter::with_units(Unit::Celsius, Unit::Meter),
        Err(UnitError::IncompatibleUnits {
            from: Unit::Celsius,
            to: Unit::Meter,
        })
    );

    let mut converter = UnitConverter::new(UnitCategory::Length);
    let original = converter.clone();
    assert_eq!(
        converter.set_from_unit(Unit::Celsius),
        Err(UnitError::UnitNotInCategory {
            category: UnitCategory::Length,
            unit: Unit::Celsius,
        })
    );
    assert_eq!(converter, original);
    assert_eq!(
        converter.set_to_unit(Unit::Kilogram),
        Err(UnitError::UnitNotInCategory {
            category: UnitCategory::Length,
            unit: Unit::Kilogram,
        })
    );
    assert_eq!(converter, original);
    assert_eq!(
        converter.set_units(Unit::Meter, Unit::Celsius),
        Err(UnitError::UnitNotInCategory {
            category: UnitCategory::Length,
            unit: Unit::Celsius,
        })
    );
    assert_eq!(converter, original);
}

#[test]
fn conversion_overflow_is_reported() {
    let converter = UnitConverter::with_units(Unit::Kilometer, Unit::Meter).unwrap();
    assert_eq!(converter.convert(Decimal::MAX), Err(UnitError::Overflow));
}

#[test]
fn category_changes_reset_selection_and_keep_same_category_selection() {
    let mut converter = UnitConverter::new(UnitCategory::Length);
    converter.set_units(Unit::Mile, Unit::Kilometer).unwrap();
    converter.set_category(UnitCategory::Length);
    assert_eq!(converter.from_unit(), Unit::Mile);
    assert_eq!(converter.to_unit(), Unit::Kilometer);

    converter.set_category(UnitCategory::Mass);
    assert_eq!(converter.category(), UnitCategory::Mass);
    assert_eq!(converter.from_unit(), Unit::Kilogram);
    assert_eq!(converter.to_unit(), Unit::Pound);

    converter.set_from_unit(Unit::Pound).unwrap();
    converter.set_to_unit(Unit::Kilogram).unwrap();
    converter.swap();
    assert_eq!(converter.from_unit(), Unit::Kilogram);
    assert_eq!(converter.to_unit(), Unit::Pound);
    assert_close(converter.convert(dec("1")).unwrap(), "2.2046226218487758");
}

#[test]
fn convert_formatted_honors_format_options_and_preserves_exact_convert() {
    let km = UnitConverter::with_units(Unit::Meter, Unit::Kilometer).unwrap();
    assert_eq!(
        convert(Unit::Meter, Unit::Kilometer, "1234.5"),
        dec("1.2345")
    );
    assert_eq!(
        km.convert_formatted(dec("1234.5"), FormatOptions::default())
            .unwrap(),
        "1.2345"
    );
    let three_digits = FormatOptions {
        grouping: false,
        max_significant_digits: 3,
        ..FormatOptions::default()
    };
    assert_eq!(
        km.convert_formatted(dec("1234.5"), three_digits).unwrap(),
        "1.23"
    );
    let custom = FormatOptions {
        grouping: true,
        max_significant_digits: 16,
        decimal_separator: ',',
        group_separator: '.',
    };
    let meters = UnitConverter::with_units(Unit::Kilometer, Unit::Meter).unwrap();
    assert_eq!(
        meters.convert_formatted(dec("1234.5"), custom).unwrap(),
        "1.234.500"
    );
    let meter_to_km = UnitConverter::with_units(Unit::Meter, Unit::Kilometer).unwrap();
    assert_eq!(meter_to_km.convert(dec("1234.5")).unwrap(), dec("1.2345"));

    assert_eq!(
        meters.convert_formatted(Decimal::MAX, FormatOptions::default()),
        Err(UnitError::Overflow)
    );
    let c_to_f = UnitConverter::with_units(Unit::Celsius, Unit::Fahrenheit).unwrap();
    assert_eq!(
        c_to_f.convert_formatted(Decimal::MAX, FormatOptions::default()),
        Err(UnitError::Overflow)
    );
}

#[test]
fn temperature_negative_edges_and_absolute_zero() {
    assert_eq!(convert(Unit::Celsius, Unit::Kelvin, "-273.15"), dec("0"));
    assert_eq!(convert(Unit::Fahrenheit, Unit::Kelvin, "-459.67"), dec("0"));
    assert_eq!(
        convert(Unit::Fahrenheit, Unit::Kelvin, "-40"),
        dec("233.15")
    );
    assert_eq!(
        convert(Unit::Celsius, Unit::Fahrenheit, "-273.15"),
        dec("-459.67")
    );
    assert_eq!(convert(Unit::Kelvin, Unit::Fahrenheit, "0"), dec("-459.67"));
    assert_eq!(convert(Unit::Kelvin, Unit::Celsius, "0"), dec("-273.15"));
    assert_eq!(
        convert(Unit::Kelvin, Unit::Fahrenheit, "233.15"),
        dec("-40")
    );
    assert_eq!(convert(Unit::Celsius, Unit::Celsius, "-12.5"), dec("-12.5"));
    assert_eq!(convert(Unit::Kelvin, Unit::Kelvin, "-5"), dec("-5"));
}

#[test]
fn data_si_and_iec_edges_and_large_values() {
    assert_eq!(
        convert(Unit::Kilobyte, Unit::Kibibyte, "1"),
        dec("0.9765625")
    );
    assert_eq!(convert(Unit::Kibibyte, Unit::Kilobyte, "1"), dec("1.024"));
    assert_eq!(
        convert(Unit::Gigabyte, Unit::Gibibyte, "1"),
        dec("0.931322574615478515625")
    );
    assert_eq!(
        convert(Unit::Tebibyte, Unit::Terabyte, "1"),
        dec("1.099511627776")
    );
    assert_eq!(convert(Unit::Byte, Unit::Bit, "0.125"), dec("1"));
    assert_eq!(convert(Unit::Bit, Unit::Byte, "1"), dec("0.125"));
    assert_eq!(
        convert(Unit::Terabyte, Unit::Byte, "1"),
        dec("1000000000000")
    );
    assert_eq!(
        convert(Unit::Tebibyte, Unit::Byte, "1"),
        dec("1099511627776")
    );
    assert_eq!(
        UnitConverter::with_units(Unit::Byte, Unit::Meter),
        Err(UnitError::IncompatibleUnits {
            from: Unit::Byte,
            to: Unit::Meter,
        })
    );
}

#[test]
fn every_unit_round_trips_its_label_and_symbol() {
    for category in UnitCategory::ALL {
        let units = category.units();
        assert!(units.len() >= 2, "{category:?} needs a default pair");
        assert_eq!(UnitCategory::from_name(category.label()).unwrap(), category);
        for &unit in units {
            assert_eq!(unit.category(), category);
            assert!(!unit.label().is_empty());
            assert!(!unit.symbol().is_empty());
            assert_eq!(Unit::from_name(category, unit.label()).unwrap(), unit);
            assert_eq!(Unit::from_name(category, unit.symbol()).unwrap(), unit);
        }
    }
}

#[test]
#[rustfmt::skip]
fn default_converter_is_us_volume_and_categories_follow_official_order() {
    let converter = UnitConverter::default();
    assert_eq!(converter.category(), UnitCategory::Volume);
    assert_eq!(converter.from_unit(), Unit::Milliliter);
    assert_eq!(converter.to_unit(), Unit::TeaspoonUs);
    assert_eq!(UnitCategory::ALL[0], UnitCategory::Volume);
    assert_eq!(UnitCategory::Mass.label(), "Weight and mass");
    assert_eq!(UnitCategory::from_name("Weight and mass").unwrap(), UnitCategory::Mass);
    assert_eq!(UnitCategory::from_name("mass").unwrap(), UnitCategory::Mass);
    assert_eq!(UnitCategory::Length.default_units(), (Unit::Centimeter, Unit::Inch));
    assert_eq!(UnitCategory::Temperature.default_units(), (Unit::Celsius, Unit::Fahrenheit));
    assert_eq!(UnitCategory::Time.default_units(), (Unit::Hour, Unit::Minute));
    assert_eq!(UnitCategory::Energy.default_units(), (Unit::Joule, Unit::Kilocalorie));
    assert_eq!(UnitCategory::Power.default_units(), (Unit::Kilowatt, Unit::Horsepower));
    assert_eq!(UnitCategory::Pressure.default_units(), (Unit::Atmosphere, Unit::Bar));
    assert_eq!(UnitCategory::Data.default_units(), (Unit::Gigabyte, Unit::Megabyte));
}
