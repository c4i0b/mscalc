use super::*;

fn key_event(key: egui::Key) -> egui::Event {
    key_event_with_modifiers(key, egui::Modifiers::NONE)
}

fn key_event_with_modifiers(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

#[test]
fn button_colors_come_from_theme() {
    for theme in [Theme::light(), Theme::dark()] {
        let key = button_colors(&theme, ButtonKind::Key);
        assert_eq!(key.background, theme.key_background);
        assert_eq!(key.hover, theme.key_hover);
        assert_eq!(key.text, theme.key_text);
        assert_ne!(key.hover, key.background);

        for kind in [ButtonKind::Function, ButtonKind::Operator] {
            let button = button_colors(&theme, kind);
            assert_eq!(button.background, theme.function_key_background);
            assert_eq!(button.hover, theme.function_key_hover);
            assert_eq!(button.text, theme.function_key_text);
            assert_ne!(button.hover, button.background);
        }

        let accent = button_colors(&theme, ButtonKind::Accent);
        assert_eq!(accent.background, theme.accent);
        assert_eq!(accent.hover, theme.accent_hover);
        assert_eq!(accent.text, theme.accent_text);
        assert_ne!(accent.hover, accent.background);
    }
}

#[test]
fn button_font_sizes_follow_button_kind_and_adaptive_thresholds() {
    assert_eq!(button_font_size(ButtonKind::Key), DIGIT_FONT_SIZE);
    assert_eq!(button_font_size(ButtonKind::Accent), DIGIT_FONT_SIZE);
    assert!(button_font_size(ButtonKind::Operator) > button_font_size(ButtonKind::Function));
    assert!(button_font_size(ButtonKind::Key) > button_font_size(ButtonKind::Operator));
    assert_eq!(
        KeypadFontScale::for_button_height(43.9),
        KeypadFontScale::Small
    );
    assert_eq!(
        KeypadFontScale::for_button_height(44.0),
        KeypadFontScale::Medium
    );
    assert_eq!(
        KeypadFontScale::for_button_height(55.0),
        KeypadFontScale::Medium
    );
    assert_eq!(
        KeypadFontScale::for_button_height(88.0),
        KeypadFontScale::Large
    );
    let small = egui::vec2(76.0, 41.0);
    let medium = egui::vec2(86.0, 55.0);
    let large = egui::vec2(120.0, 110.0);
    assert_eq!(button_font_size_for(ButtonKind::Key, small), 18.0);
    assert_eq!(
        button_font_size_for(ButtonKind::Key, medium),
        DIGIT_FONT_SIZE
    );
    assert_eq!(button_font_size_for(ButtonKind::Key, large), 38.0);
    assert_eq!(
        button_font_size_for(ButtonKind::Operator, medium),
        OPERATOR_FONT_SIZE
    );
    assert_eq!(
        button_font_size_for(ButtonKind::Function, medium),
        FUNCTION_FONT_SIZE
    );
    assert!(button_font_size_for(ButtonKind::Function, small) < FUNCTION_FONT_SIZE);
    assert!(button_font_size_for(ButtonKind::Function, large) > FUNCTION_FONT_SIZE);
    assert_eq!(BUTTON_CORNER_RADIUS, 4);
    assert_eq!(KEY_SPACING, 2.0);
}

#[test]
fn display_height_stays_proportional_and_bounded() {
    assert_eq!(display_height(0.0), 0.0);
    let normal = display_height(516.0);
    assert!(normal > 0.0);
    assert!(normal < 516.0);
    let short = display_height(100.0);
    assert!(short > 0.0);
    assert!(short <= 40.0);
}

#[test]
fn keypad_fills_available_area_on_whole_pixel_grid() {
    let width = WINDOW_SIZE[0] - 2.0 * KEYPAD_MARGIN as f32;
    let height = WINDOW_SIZE[1] - 2.0 * KEYPAD_MARGIN as f32;
    let display = display_height(height - TOP_BAR_HEIGHT).floor();
    assert_eq!(display, 110.0);
    let keypad = egui::vec2(width, height - TOP_BAR_HEIGHT - display - MEMORY_ROW_HEIGHT);
    assert_eq!(keypad, egui::vec2(350.0, 340.0));
    let size = keypad_button_size(keypad);
    assert_eq!(size, egui::vec2(86.0, 55.0));
    assert_eq!(
        size.x * standard::GRID_COLUMNS as f32
            + KEY_SPACING * (standard::GRID_COLUMNS as f32 - 1.0),
        width
    );
    assert_eq!(
        size.y * standard::GRID_ROWS as f32 + KEY_SPACING * (standard::GRID_ROWS as f32 - 1.0),
        keypad.y
    );
}

#[test]
fn keypad_button_size_collapses_safely_when_tiny() {
    assert_eq!(keypad_button_size(egui::vec2(0.0, 0.0)), egui::Vec2::ZERO);
    assert_eq!(
        grid_button_size(egui::vec2(0.0, 0.0), 5, 7),
        egui::Vec2::ZERO
    );
}

#[test]
fn mode_parses_cli_values() {
    assert_eq!(Mode::parse("std"), Ok(Mode::Standard));
    assert_eq!(Mode::parse("sci"), Ok(Mode::Scientific));
    assert_eq!(Mode::parse("prog"), Ok(Mode::Programmer));
    assert_eq!(Mode::parse("date"), Ok(Mode::Date));
    assert_eq!(Mode::parse("unit"), Ok(Mode::Unit));
    assert_eq!(Mode::parse("graph"), Ok(Mode::Graphing));
    assert!(Mode::parse("unknown").is_err());
    assert_eq!(Mode::default(), Mode::Standard);
}

#[test]
fn mode_labels_are_stable() {
    assert_eq!(Mode::Standard.label(), "Std");
    assert_eq!(Mode::Scientific.label(), "Sci");
    assert_eq!(Mode::Programmer.label(), "Prog");
    assert_eq!(Mode::Date.label(), "Date");
    assert_eq!(Mode::Unit.label(), "Unit");
    assert_eq!(Mode::Graphing.label(), "Graph");
}

#[test]
fn display_error_messages_follow_language() {
    let mut models = Models::default();
    for action in [
        Action::Digit(1),
        Action::Divide,
        Action::Digit(0),
        Action::Equals,
    ] {
        models.standard.handle(action);
    }
    assert_eq!(
        mode_display_text(&models, Mode::Standard, Language::En).0,
        "Cannot divide by zero"
    );
    assert_eq!(
        mode_display_text(&models, Mode::Standard, Language::PtBr).0,
        "Não é possível dividir por zero"
    );
}

#[test]
fn settings_reset_returns_to_standard_and_default_converter() {
    let mut models = Models::default();
    let mut state = UiState {
        mode: Mode::Scientific,
        show_mode_menu: true,
        ..UiState::default()
    };
    models.unit = crate::calc::UnitConverter::new(crate::calc::UnitCategory::Length);
    let settings = Settings::default();
    reset_view_to_defaults(&mut models, &mut state, &settings);
    assert_eq!(state.mode, Mode::Standard);
    assert!(!state.show_mode_menu);
    assert_eq!(models.unit.category(), crate::calc::UnitCategory::Volume);
}

#[test]
fn minimum_window_size_matches_original_and_covers_every_mode() {
    assert_eq!(MIN_WINDOW_SIZE, [320.0, 500.0]);
    for mode in TOP_BAR_MODES {
        let min = min_window_size(mode);
        assert_eq!(min, MIN_WINDOW_SIZE);
        assert!(min[1] > min[0], "portrait minimum expected for {mode:?}");
    }
}

#[test]
fn scientific_trigonometry_button_opens_menu_on_click() {
    use crate::calc::scientific::{LayoutSpace, SECTION_GAP, layout_metrics};
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let size = egui::vec2(350.0, 372.0);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
    let metrics = layout_metrics(
        LayoutSpace {
            width: size.x,
            height: size.y,
            spacing: KEY_SPACING,
            memory_height: MEMORY_ROW_HEIGHT,
            history_height: HISTORY_HEIGHT,
        },
        false,
    );
    let button_width = (size.x - KEY_SPACING) / 2.0;
    let click_pos = egui::pos2(
        button_width / 2.0,
        metrics.angle_height
            + SECTION_GAP
            + MEMORY_ROW_HEIGHT
            + SECTION_GAP
            + metrics.operator_height / 2.0,
    );
    let mut scientific = crate::calc::Scientific::new();
    let mut run = |events: Vec<egui::Event>| {
        let input = egui::RawInput {
            screen_rect: Some(screen),
            events,
            ..egui::RawInput::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            let mut show_history = false;
            super::scientific::show_with_history(
                ui,
                &mut scientific,
                &Theme::light(),
                &mut show_history,
            );
        });
        output.textures_delta.clear();
        output.platform_output.accesskit_update
    };
    let _ = run(vec![egui::Event::PointerMoved(click_pos)]);
    let _ = run(vec![egui::Event::PointerButton {
        pos: click_pos,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    }]);
    let _ = run(vec![egui::Event::PointerButton {
        pos: click_pos,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    }]);
    let tree = run(vec![]).expect("accesskit tree");
    let labels: Vec<&str> = tree.nodes.iter().filter_map(|(_, n)| n.label()).collect();
    assert!(
        labels.contains(&"sin"),
        "trig menu did not stay open: {labels:?}"
    );
}

#[test]
fn settings_focus_moves_on_open_and_returns_to_menu_on_close() {
    let ctx = egui::Context::default();
    let theme = Theme::light();
    let mut models = Models::default();
    let mut state = UiState::default();
    let mut settings = Settings::default();
    let mut run = |events: Vec<egui::Event>, state: &mut UiState, settings: &mut Settings| {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(WINDOW_SIZE[0], WINDOW_SIZE[1]),
            )),
            events,
            ..egui::RawInput::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            show(ui, &mut models, state, settings, &theme);
        });
        output.textures_delta.clear();
    };
    run(vec![], &mut state, &mut settings);
    run(vec![key_event(egui::Key::F1)], &mut state, &mut settings);
    assert!(state.show_settings);
    assert_eq!(
        ctx.memory(|memory| memory.focused()),
        Some(super::settings::back_button_id())
    );
    run(vec![key_event(egui::Key::Space)], &mut state, &mut settings);
    assert!(!state.show_settings);
    assert_eq!(
        ctx.memory(|memory| memory.focused()),
        Some(super::top_bar::menu_button_id())
    );
    run(vec![], &mut state, &mut settings);
    assert_eq!(
        ctx.memory(|memory| memory.focused()),
        Some(super::top_bar::menu_button_id())
    );
    run(vec![key_event(egui::Key::F1)], &mut state, &mut settings);
    assert!(state.show_settings);
    run(
        vec![key_event(egui::Key::Escape)],
        &mut state,
        &mut settings,
    );
    assert!(!state.show_settings);
    assert_eq!(
        ctx.memory(|memory| memory.focused()),
        Some(super::top_bar::menu_button_id())
    );
}
