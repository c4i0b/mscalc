use super::*;
use crate::i18n::{Language, format_options};
use crate::ui::view::unit::MAX_INPUT_DIGITS;
use rust_decimal::Decimal;

fn digits(text: &str) -> usize {
    text.chars().filter(char::is_ascii_digit).count()
}

#[test]
fn keypad_digits_append_with_a_digit_limit() {
    let mut state = UnitUi::default();
    state.input = "0".to_string();
    state.press_digit(7);
    assert_eq!(state.input, "7");
    state.press_digit(5);
    assert_eq!(state.input, "75");
    for _ in 0..30 {
        state.press_digit(9);
    }
    assert_eq!(digits(&state.input), MAX_INPUT_DIGITS);
    state.press_digit(10);
    assert_eq!(digits(&state.input), MAX_INPUT_DIGITS);
    state.input = "nope".to_string();
    state.press_digit(3);
    assert_eq!(state.input, "3");
}

#[test]
fn keypad_decimal_point_is_unique_and_validates_typing() {
    let mut state = UnitUi::default();
    state.input = "0".to_string();
    state.press_decimal();
    assert_eq!(state.input, "0.");
    state.press_digit(5);
    state.press_decimal();
    assert_eq!(state.input, "0.5");
    state.input = "nope".to_string();
    state.press_decimal();
    assert_eq!(state.input, "0.");
    state.input = "-".to_string();
    state.press_decimal();
    assert_eq!(state.input, "-0.");
}

#[test]
fn keypad_backspace_and_clear_entry_edit_input() {
    let mut state = UnitUi::default();
    state.input = "125".to_string();
    state.backspace();
    assert_eq!(state.input, "12");
    state.backspace();
    state.backspace();
    assert_eq!(state.input, "0");
    state.backspace();
    assert_eq!(state.input, "0");
    state.input = "-5".to_string();
    state.backspace();
    assert_eq!(state.input, "0");
    state.input = "1.5".to_string();
    state.backspace();
    assert_eq!(state.input, "1.");
    state.input = "42".to_string();
    state.clear_entry();
    assert_eq!(state.input, "0");
}

#[test]
fn keypad_toggles_sign_only_for_numbers() {
    let mut state = UnitUi::default();
    state.input = "1".to_string();
    let converter = UnitConverter::new(UnitCategory::Temperature);
    state.sync_category(&converter);
    state.toggle_sign();
    assert_eq!(state.input, "-1");
    state.toggle_sign();
    assert_eq!(state.input, "1");
    state.input = "0.5".to_string();
    state.toggle_sign();
    assert_eq!(state.input, "-0.5");
    state.input = "0".to_string();
    state.toggle_sign();
    assert_eq!(state.input, "0");
    state.input = "nope".to_string();
    state.toggle_sign();
    assert_eq!(state.input, "nope");
}

#[test]
fn keypad_grid_matches_the_windows_layout() {
    let labels: Vec<Vec<&str>> = KEYPAD
        .iter()
        .map(|row| row.iter().map(|key| key.label()).collect())
        .collect();
    assert_eq!(
        labels,
        [
            ["", "CE", "⌫"],
            ["7", "8", "9"],
            ["4", "5", "6"],
            ["1", "2", "3"],
            ["±", "0", "."],
        ]
    );
    assert_eq!(
        UnitKey::Decimal.label_for(format_options(Language::PtBr)),
        ","
    );
    assert_eq!(
        UnitKey::Decimal.label_for(format_options(Language::En)),
        "."
    );
}

#[test]
fn swap_button_is_labeled_focusable_and_activates_from_keyboard() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let theme = Theme::light();
    let mut activated = false;
    let mut frame = |events, capture: bool| -> Option<egui::accesskit::TreeUpdate> {
        let mut output = ctx.run_ui(
            egui::RawInput {
                events,
                ..egui::RawInput::default()
            },
            |ui| {
                if swap_button(ui, &theme, egui::vec2(88.0, 30.0), "Swap", "Swap units") {
                    activated = true;
                }
            },
        );
        let tree = if capture {
            output.platform_output.accesskit_update.take()
        } else {
            None
        };
        output.textures_delta.clear();
        tree
    };
    let update = frame(Vec::new(), true).expect("accesskit tree");
    assert!(update.nodes.iter().any(|(_, node)| {
        node.role() == egui::Role::Button && node.label() == Some("Swap units")
    }));
    frame(vec![key_event(egui::Key::Tab)], false);
    frame(vec![key_event(egui::Key::Space)], false);
    assert!(activated);
}

fn key_event(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

use crate::calc::unit::UnitSide;
use crate::calc::{Unit, UnitCategory, UnitConverter};
use crate::ui::view::unit::{UnitUi, show_with_format};

#[test]
fn bidirectional_state_swap_copy_and_suggestions() {
    let mut converter = UnitConverter::with_units(Unit::Meter, Unit::Kilometer).unwrap();
    let mut state = UnitUi::default();
    state.sync_category(&converter);
    assert_eq!(
        state.to_text_with(&converter, format_options(Language::En)),
        "0.001"
    );
    assert_eq!(
        state.set_to_text(&converter, "2"),
        Ok(Decimal::new(2000, 0))
    );
    assert_eq!(
        state.from_text_with(&converter, format_options(Language::En)),
        "2,000"
    );
    state.press_digit(5);
    assert_eq!(
        state.from_text_with(&converter, format_options(Language::En)),
        "25,000"
    );
    state.swap(&mut converter);
    assert_eq!(converter.from_unit(), Unit::Kilometer);
    assert_eq!(state.active_text(), "25000");
    state.set_from_text(&converter, "nope").unwrap_err();
    assert_eq!(
        state.copy_text_with(&converter, format_options(Language::PtBr)),
        "nope"
    );
    assert_eq!(
        state.error_localized(&converter, Language::PtBr).as_deref(),
        Some("Entrada inválida")
    );
    state.press_digit(4);
    assert_eq!(
        state.to_text_with(&converter, format_options(Language::PtBr)),
        "4.000"
    );
    assert_eq!(
        state.from_text_with(&converter, format_options(Language::PtBr)),
        "4"
    );
    state.set_to_text(&converter, "2").unwrap();
    assert_eq!(
        state.from_text_with(&converter, format_options(Language::PtBr)),
        "0,002"
    );
    assert_eq!(
        state.copy_text_with(&converter, format_options(Language::PtBr)),
        "2"
    );
    state.set_from_text(&converter, "1,5").unwrap();
    assert_eq!(
        state.from_text_with(&converter, format_options(Language::PtBr)),
        "1,5"
    );
    assert_eq!(
        state.to_text_with(&converter, format_options(Language::PtBr)),
        "1.500"
    );
    let volume = UnitConverter::with_units(Unit::Milliliter, Unit::TeaspoonUs).unwrap();
    let mut volume_state = UnitUi::default();
    volume_state.sync_category(&volume);
    assert_eq!(
        volume_state.about_equal_suggestions_with(&volume, format_options(Language::PtBr)),
        vec![
            (Unit::CubicCentimeter, "1".to_string()),
            (Unit::TeaspoonUk, "0,169".to_string()),
        ]
    );

    let mut temp = UnitConverter::with_units(Unit::Celsius, Unit::Fahrenheit).unwrap();
    let mut hot = UnitUi::default();
    hot.sync_category(&temp);
    hot.set_from_text(&temp, "-40").unwrap();
    assert_eq!(hot.active_text(), "-40");
    hot.activate(UnitSide::To, &temp);
    assert_eq!(hot.active_text(), "-40");
    hot.toggle_sign();
    assert_eq!(hot.active_text(), "40");
    assert_eq!(
        hot.copy_text_with(&temp, format_options(Language::En)),
        "40"
    );
    hot.swap(&mut temp);
    assert_eq!(temp.from_unit(), Unit::Fahrenheit);
    assert_eq!(temp.to_unit(), Unit::Celsius);
    let length = UnitConverter::with_units(Unit::Meter, Unit::Centimeter).unwrap();
    let mut plain = UnitUi::default();
    plain.sync_category(&length);
    assert!(!plain.supports_negative());
    plain.toggle_sign();
    assert_eq!(plain.active_text(), "1");
    plain.paste_text(&length, " -1 234,5 ").unwrap();
    assert_eq!(plain.active_text(), "1234.5");
}

#[test]
fn show_localized_exposes_display_boxes_keypad_and_negative_toggle_state() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let theme = Theme::light();
    let mut converter = UnitConverter::new(UnitCategory::Length);
    let mut state = UnitUi::default();
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(360.0, 540.0),
            )),
            events: vec![egui::Event::Paste("-2,5".to_owned())],
            ..egui::RawInput::default()
        },
        |ui| {
            show_with_format(
                ui,
                &mut converter,
                &mut state,
                Language::En,
                format_options(Language::En),
                &theme,
            );
        },
    );
    assert_eq!(state.active_text(), "2.5");
    let update = output
        .platform_output
        .accesskit_update
        .take()
        .expect("accesskit tree update");
    output.textures_delta.clear();
    let node = |label: &str| {
        update.nodes.iter().find_map(|(_, node)| {
            (node.role() == egui::Role::Button && node.label() == Some(label)).then_some(node)
        })
    };
    for label in ["7", "0", "CE", "Backspace", "±", "."] {
        assert!(node(label).is_some(), "missing keypad button {label}");
    }
    assert!(node("±").is_some_and(|node| node.is_disabled()));
    assert!(update.nodes.iter().any(|(_, node)| {
        node.role() == egui::Role::TextInput
            && node.label().is_some_and(|label| label.starts_with("From:"))
    }));
    assert!(update.nodes.iter().any(|(_, node)| {
        node.role() == egui::Role::TextInput
            && node.label().is_some_and(|label| label.starts_with("To:"))
    }));
}

#[test]
    #[rustfmt::skip]
    fn show_localized_pt_br_formats_display_and_keypad_decimal() {
        let ctx = egui::Context::default(); ctx.enable_accesskit();
        let theme = Theme::light();
        let mut converter = UnitConverter::with_units(Unit::Meter, Unit::Centimeter).unwrap();
        let mut state = UnitUi::default();
        state.set_from_text(&converter, "1,5").unwrap();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(360.0, 540.0));
        let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), ..egui::RawInput::default() }, |ui| {
            show_with_format(
                ui,
                &mut converter,
                &mut state,
                Language::PtBr,
                format_options(Language::PtBr),
                &theme,
            );
        });
        let update = output.platform_output.accesskit_update.take().expect("tree");
        output.textures_delta.clear();
        assert!(update.nodes.iter().any(|(_, node)| node.role() == egui::Role::Button && node.label() == Some(",")));
        assert!(update.nodes.iter().any(|(_, node)| node.role() == egui::Role::TextInput && node.label() == Some("De: 1,5")));
        assert!(update.nodes.iter().any(|(_, node)| node.role() == egui::Role::TextInput && node.label() == Some("Para: 150")));
    }
#[test]
    #[rustfmt::skip]
    fn show_with_format_uses_explicit_separators_over_language() {
        let ctx = egui::Context::default(); ctx.enable_accesskit();
        let theme = Theme::light();
        let mut converter = UnitConverter::with_units(Unit::Meter, Unit::Kilometer).unwrap();
        let mut state = UnitUi::default();
        state.set_from_text(&converter, "1.5").unwrap();
        let comma = crate::calc::format::FormatOptions {
            decimal_separator: ',',
            group_separator: '.',
            ..crate::calc::format::FormatOptions::default()
        };
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(360.0, 540.0));
        let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), ..egui::RawInput::default() }, |ui| {
            show_with_format(ui, &mut converter, &mut state, Language::En, comma, &theme);
        });
        let update = output.platform_output.accesskit_update.take().expect("tree");
        output.textures_delta.clear();
        assert!(update.nodes.iter().any(|(_, node)| node.role() == egui::Role::Button && node.label() == Some(",")));
        assert!(update.nodes.iter().any(|(_, node)| node.role() == egui::Role::TextInput && node.label() == Some("From: 1,5")));
        assert!(update.nodes.iter().any(|(_, node)| node.role() == egui::Role::TextInput && node.label() == Some("To: 0,0015")));
    }
