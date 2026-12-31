use super::*;
use crate::calc::unit::{Unit, UnitCategory};
use crate::i18n::{Language, format_options};

fn dec(text: &str) -> Decimal {
    Decimal::from_str(text).unwrap()
}

#[test]
fn parse_accepts_space_grouping_for_french_and_russian() {
    assert_eq!(parse_text("1 234,5").unwrap(), dec("1234.5"));
    assert_eq!(parse_text("12 345,25").unwrap(), dec("12345.25"));
}

#[test]
fn editing_keys_apply_to_the_active_side() {
    let mut input = UnitInput::default();
    input.press_digit(2);
    assert_eq!(input.text(), "12");
    input.press_decimal();
    input.press_digit(5);
    assert_eq!(input.text(), "12.5");
    input.backspace();
    assert_eq!(input.text(), "12.");
    input.clear_entry();
    assert_eq!(input.text(), "0");
    input.toggle_sign();
    assert_eq!(input.text(), "0");
    input.press_digit(3);
    input.toggle_sign();
    assert_eq!(input.text(), "-3");
    input.toggle_sign();
    assert_eq!(input.text(), "3");
    input.press_digit(10);
    assert_eq!(input.text(), "3");
    let mut invalid = UnitInput::from_encoded("nope");
    invalid.press_digit(7);
    assert_eq!(invalid.text(), "7");
    invalid.clear_entry();
    invalid.press_decimal();
    assert_eq!(invalid.text(), "0.");
}

#[test]
fn encoding_round_trips_both_sides_and_legacy_plain_text() {
    let plain = UnitInput::from_encoded("1.5");
    assert_eq!(plain.active(), UnitSide::From);
    assert_eq!(plain.text(), "1.5");
    assert_eq!(plain.to_encoded(), "1.5");

    let mut to = plain.clone();
    let converter = UnitConverter::with_units(Unit::Meter, Unit::Kilometer).unwrap();
    to.activate(UnitSide::To, &converter).unwrap();
    assert_eq!(to.active(), UnitSide::To);
    assert_eq!(to.text(), "0.0015");
    let encoded = to.to_encoded();
    let decoded = UnitInput::from_encoded(&encoded);
    assert_eq!(decoded, to);
    assert_eq!(decoded.to_encoded(), encoded);
}

#[test]
fn activation_and_editing_convert_both_directions() {
    let converter = UnitConverter::with_units(Unit::Kilometer, Unit::Meter).unwrap();
    let mut input = UnitInput::default();
    assert_eq!(input.complement_decimal(&converter), Ok(dec("1000")));

    assert_eq!(input.set_to_text(&converter, "2500"), Ok(dec("2.5")));
    assert_eq!(input.active(), UnitSide::To);
    assert_eq!(input.complement_decimal(&converter), Ok(dec("2.5")));

    input.press_digit(4);
    assert_eq!(input.text(), "25004");
    assert_eq!(input.complement_decimal(&converter), Ok(dec("25.004")));

    input.set_from_text(&converter, "2.5").unwrap();
    assert_eq!(input.active(), UnitSide::From);
    assert_eq!(input.complement_decimal(&converter), Ok(dec("2500")));
    assert_eq!(input.activate(UnitSide::To, &converter), Ok(dec("2500")));
    assert_eq!(input.active(), UnitSide::To);
    assert_eq!(input.text(), "2500");
    assert_eq!(input.activate(UnitSide::From, &converter), Ok(dec("2.5")));
    assert_eq!(input.text(), "2.5");
}

#[test]
fn swap_exchanges_units_and_active_value() {
    let mut converter = UnitConverter::with_units(Unit::Meter, Unit::Kilometer).unwrap();
    let mut input = UnitInput::default();
    input.swap(&mut converter);
    assert_eq!(converter.from_unit(), Unit::Kilometer);
    assert_eq!(converter.to_unit(), Unit::Meter);
    assert_eq!(input.text(), "0.001");
    assert_eq!(input.complement_decimal(&converter), Ok(dec("1")));

    input.set_to_text(&converter, "5").unwrap();
    input.swap(&mut converter);
    assert_eq!(converter.from_unit(), Unit::Meter);
    assert_eq!(converter.to_unit(), Unit::Kilometer);
    assert_eq!(input.active(), UnitSide::To);
    assert_eq!(input.text(), "0.005");
    assert_eq!(input.complement_decimal(&converter), Ok(dec("5")));
}

#[test]
fn invalid_input_and_overflow_surface_errors() {
    let converter = UnitConverter::with_units(Unit::Kilometer, Unit::Meter).unwrap();
    let mut input = UnitInput::default();
    assert_eq!(
        input.set_from_text(&converter, "nope"),
        Err(UnitInputError::InvalidInput)
    );
    assert_eq!(
        input.set_to_text(&converter, "."),
        Err(UnitInputError::InvalidInput)
    );
    assert_eq!(input.set_from_text(&converter, "1."), Ok(dec("1000")));
    let huge = UnitConverter::with_units(Unit::Kilometer, Unit::Meter).unwrap();
    let input = UnitInput {
        active: UnitSide::From,
        text: Decimal::MAX.to_string(),
    };
    assert_eq!(
        input.complement_decimal(&huge),
        Err(UnitInputError::Conversion(UnitError::Overflow))
    );
    let mut input = UnitInput {
        active: UnitSide::From,
        text: "7".to_string(),
    };
    input.swap(&mut { UnitConverter::with_units(Unit::Meter, Unit::Kilometer).unwrap() });
    assert_eq!(input.text(), "0.007");
}

#[test]
fn invalid_text_round_trips_through_swap_and_recovers_on_next_digit() {
    let mut converter = UnitConverter::with_units(Unit::Meter, Unit::Kilometer).unwrap();
    let mut input = UnitInput::default();
    assert_eq!(
        input.set_from_text(&converter, "nope"),
        Err(UnitInputError::InvalidInput)
    );
    assert_eq!(input.active(), UnitSide::From);
    assert_eq!(
        input.activate(UnitSide::To, &converter),
        Err(UnitInputError::InvalidInput)
    );
    assert_eq!(input.active(), UnitSide::From);
    input.swap(&mut converter);
    assert_eq!(converter.from_unit(), Unit::Kilometer);
    assert_eq!(converter.to_unit(), Unit::Meter);
    assert_eq!(input.text(), "nope");
    assert_eq!(
        input.complement_decimal(&converter),
        Err(UnitInputError::InvalidInput)
    );
    input.press_digit(4);
    assert_eq!(input.text(), "4");
    assert_eq!(input.complement_decimal(&converter), Ok(dec("4000")));
}

#[test]
fn swap_preserves_active_side_and_physical_value() {
    let mut converter = UnitConverter::with_units(Unit::Meter, Unit::Kilometer).unwrap();
    let mut input = UnitInput::default();
    input.set_to_text(&converter, "2").unwrap();
    assert_eq!(input.active(), UnitSide::To);
    input.swap(&mut converter);
    assert_eq!(input.active(), UnitSide::To);
    assert_eq!(converter.from_unit(), Unit::Kilometer);
    assert_eq!(converter.to_unit(), Unit::Meter);
    assert_eq!(input.text(), "2000");
    assert_eq!(input.complement_decimal(&converter), Ok(dec("2")));
}

#[test]
fn display_formatting_rounds_long_conversions_and_keeps_grouping() {
    let foot = UnitConverter::with_units(Unit::Meter, Unit::Foot).unwrap();
    let value = foot.convert(dec("1")).unwrap();
    assert_eq!(format_display_value(value), "3.28083989501");
    assert_eq!(format_input_value(value), "3.28083989501");
    let meters = UnitConverter::with_units(Unit::Kilometer, Unit::Meter).unwrap();
    let converted = meters.convert(dec("1234.5")).unwrap();
    assert_eq!(format_display_value(converted), "1,234,500");
    let pt = format_options(Language::PtBr);
    assert_eq!(format_display_value_with(dec("1234.5"), pt), "1.234,5");
    assert_eq!(format_display_value_with(value, pt), "3,28083989501");
    assert_eq!(localize_input_text("1234.5", pt), "1234,5");
    assert_eq!(
        localize_input_text("1234.5", format_options(Language::En)),
        "1234.5"
    );
}

#[test]
fn parsing_accepts_dot_and_comma_decimals() {
    assert_eq!(parse_text("1.5"), Ok(dec("1.5")));
    assert_eq!(parse_text("1,5"), Ok(dec("1.5")));
    assert_eq!(parse_text(" 1.234,5 "), Ok(dec("1234.5")));
    assert_eq!(parse_text("1,234.5"), Ok(dec("1234.5")));
    assert_eq!(parse_text("1."), Ok(dec("1")));
    assert_eq!(parse_text("."), Err(UnitInputError::InvalidInput));
    assert_eq!(parse_text("nope"), Err(UnitInputError::InvalidInput));
    let converter = UnitConverter::with_units(Unit::Meter, Unit::Centimeter).unwrap();
    let mut input = UnitInput::default();
    assert_eq!(input.set_from_text(&converter, "1,5"), Ok(dec("150")));
    assert_eq!(input.text(), "1,5");
}

#[test]
fn sign_is_only_allowed_for_temperature_power_and_angle() {
    for category in UnitCategory::ALL {
        let converter = UnitConverter::new(category);
        let mut input = UnitInput::default();
        input.set_from_text(&converter, "-12.5").unwrap();
        let negative = category.supports_negative();
        assert_eq!(input.text().starts_with('-'), negative, "{category:?}");
        input.set_from_text(&converter, "12").unwrap();
        input.toggle_sign_for(category);
        assert_eq!(input.text().starts_with('-'), negative, "{category:?}");
    }
}

#[test]
fn pasted_text_is_sanitized_and_respects_sign_support() {
    let length = UnitConverter::with_units(Unit::Meter, Unit::Centimeter).unwrap();
    let mut input = UnitInput::default();
    assert_eq!(input.paste_text(&length, " -1 234,5 "), Ok(dec("123450")));
    assert_eq!(input.text(), "1234.5");
    let temperature = UnitConverter::new(UnitCategory::Temperature);
    assert_eq!(
        input.paste_text(&temperature, " -1 234,5 "),
        Ok(dec("-2190.1"))
    );
    assert_eq!(input.text(), "-1234.5");
    assert_eq!(sanitize_pasted_text("12.5.3", false), "125.3");
    assert_eq!(sanitize_pasted_text("nope", false), "0");
    assert_eq!(sanitize_pasted_text("-", true), "0");
}

#[test]
fn pt_br_display_round_trips_through_swap_and_keypad_entry() {
    let pt = format_options(Language::PtBr);
    let mut converter = UnitConverter::with_units(Unit::Kilometer, Unit::Meter).unwrap();
    let mut input = UnitInput::default();
    assert_eq!(input.set_from_text(&converter, "1,5"), Ok(dec("1500")));
    assert_eq!(localize_input_text(input.text(), pt), "1,5");
    assert_eq!(
        format_display_value_with(input.complement_decimal(&converter).unwrap(), pt),
        "1.500"
    );
    input.swap(&mut converter);
    assert_eq!(converter.from_unit(), Unit::Meter);
    assert_eq!(converter.to_unit(), Unit::Kilometer);
    assert_eq!(input.text(), "1500");
    assert_eq!(
        format_display_value_with(input.complement_decimal(&converter).unwrap(), pt),
        "1,5"
    );

    let keypad_converter = UnitConverter::with_units(Unit::Kilometer, Unit::Meter).unwrap();
    let mut keypad = UnitInput::default();
    keypad.clear_entry();
    keypad.press_digit(2);
    keypad.press_decimal();
    keypad.press_digit(5);
    assert_eq!(localize_input_text(keypad.text(), pt), "2,5");
    assert_eq!(
        keypad.complement_decimal(&keypad_converter),
        Ok(dec("2500"))
    );
    assert_eq!(
        format_display_value_with(keypad.complement_decimal(&keypad_converter).unwrap(), pt),
        "2.500"
    );
}
