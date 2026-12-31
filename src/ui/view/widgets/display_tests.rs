use super::*;
use crate::ui::view::standard::DisplayAction;

#[test]
fn display_exposes_accessible_label_and_value() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let theme = Theme::light();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        display(ui, "42", "6 * 7", &theme, 80.0, false);
    });
    let update = output
        .platform_output
        .accesskit_update
        .take()
        .expect("accesskit tree update");
    output.textures_delta.clear();
    assert!(update.nodes.iter().any(|(_, node)| {
        node.role() == egui::Role::Label && node.value() == Some("Display: 6 * 7 = 42")
    }));
}

#[test]
fn result_and_expression_have_weight_hierarchy() {
    assert_eq!(result_font(), fonts::semibold(DISPLAY_FONT_SIZE));
    assert_eq!(
        expression_font(),
        egui::FontId::proportional(EXPRESSION_FONT_SIZE)
    );
    assert_ne!(result_font(), expression_font());
}

#[test]
fn display_participates_in_keyboard_focus() {
    let ctx = egui::Context::default();
    let theme = Theme::light();
    let mut display_focused = false;
    let mut frame = |events| {
        let input = egui::RawInput {
            events,
            ..egui::RawInput::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            display(ui, "0", "", &theme, 80.0, false);
            display_focused = ctx.memory(|memory| memory.focused()).is_some();
        });
        output.textures_delta.clear();
    };
    frame(Vec::new());
    frame(vec![key_event(egui::Key::Tab)]);
    assert!(display_focused, "display should accept keyboard focus");
}

#[test]
fn compact_display_hides_expression_and_uses_larger_result() {
    assert!(compact_result_font().size > result_font().size);
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let theme = Theme::light();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        display(ui, "42", "6 * 7", &theme, 96.0, true);
    });
    let update = output
        .platform_output
        .accesskit_update
        .take()
        .expect("accesskit tree update");
    output.textures_delta.clear();
    assert!(update.nodes.iter().any(|(_, node)| {
        node.role() == egui::Role::Label && node.value() == Some("Display: 42")
    }));
}

#[test]
fn display_accessible_label_follows_active_language() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    crate::ui::view::set_active_language(&ctx, Language::PtBr);
    let theme = Theme::light();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        display(ui, "42", "6 * 7", &theme, 80.0, false);
    });
    let update = output
        .platform_output
        .accesskit_update
        .take()
        .expect("accesskit tree update");
    output.textures_delta.clear();
    assert!(update.nodes.iter().any(|(_, node)| {
        node.role() == egui::Role::Label && node.value() == Some("A exibição é 6 * 7 = 42")
    }));
}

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

fn pointer_event(pos: egui::Pos2, button: egui::PointerButton, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

fn run_frame(
    ctx: &egui::Context,
    theme: &Theme,
    events: Vec<egui::Event>,
    compact: bool,
    capture: bool,
) -> (DisplayResponse, Option<egui::accesskit::TreeUpdate>) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(360.0, 200.0),
        )),
        events,
        ..egui::RawInput::default()
    };
    let mut response = DisplayResponse::default();
    let mut output = ctx.run_ui(input, |ui| {
        response = display(ui, "42", "6 * 7", theme, 80.0, compact);
    });
    let update = if capture {
        output.platform_output.accesskit_update.take()
    } else {
        None
    };
    output.textures_delta.clear();
    (response, update)
}

#[test]
fn display_menu_key_shortcuts_match_menu_and_shift_f10() {
    assert!(is_display_menu_key(egui::Key::Menu, egui::Modifiers::NONE));
    assert!(is_display_menu_key(egui::Key::F10, egui::Modifiers::SHIFT));
    assert!(!is_display_menu_key(egui::Key::F10, egui::Modifiers::NONE));
    assert!(!is_display_menu_key(egui::Key::Menu, egui::Modifiers::CTRL));
    let ctrl_shift = egui::Modifiers {
        ctrl: true,
        shift: true,
        ..egui::Modifiers::NONE
    };
    assert!(!is_display_menu_key(egui::Key::F10, ctrl_shift));
}

#[test]
fn context_menu_opens_from_keyboard_and_exposes_menu_items() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let theme = Theme::light();
    run_frame(&ctx, &theme, Vec::new(), false, false);
    run_frame(&ctx, &theme, vec![key_event(egui::Key::Tab)], false, false);
    let (response, _) = run_frame(&ctx, &theme, vec![key_event(egui::Key::Menu)], false, false);
    assert!(response.menu_open, "Menu key opens the display menu");
    let (response, update) = run_frame(&ctx, &theme, Vec::new(), false, true);
    assert!(response.menu_open, "Menu stays open on the next frame");
    let update = update.expect("accesskit tree update");
    let labels: Vec<&str> = update
        .nodes
        .iter()
        .filter_map(|(_, node)| node.label())
        .collect();
    for label in ["Copy value", "Paste"] {
        assert!(labels.contains(&label), "missing menu item {label}");
    }
    assert!(!labels.contains(&"Copy expression"));
    assert!(!labels.contains(&"Clear display"));
    let menu_items: Vec<_> = update
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == egui::Role::MenuItem)
        .collect();
    assert_eq!(menu_items.len(), 2);
    let (response, _) = run_frame(
        &ctx,
        &theme,
        vec![key_event(egui::Key::Enter)],
        false,
        false,
    );
    assert_eq!(response.action, Some(DisplayAction::CopyValue));
    assert!(!response.menu_open);
}

#[test]
fn context_menu_opens_on_secondary_click_and_escape_closes_it() {
    let ctx = egui::Context::default();
    let theme = Theme::light();
    run_frame(&ctx, &theme, Vec::new(), false, false);
    let pos = egui::pos2(120.0, 40.0);
    run_frame(
        &ctx,
        &theme,
        vec![egui::Event::PointerMoved(pos)],
        false,
        false,
    );
    run_frame(
        &ctx,
        &theme,
        vec![pointer_event(pos, egui::PointerButton::Secondary, true)],
        false,
        false,
    );
    let (response, _) = run_frame(
        &ctx,
        &theme,
        vec![pointer_event(pos, egui::PointerButton::Secondary, false)],
        false,
        false,
    );
    assert!(response.menu_open, "secondary click opens the display menu");
    let (response, _) = run_frame(
        &ctx,
        &theme,
        vec![key_event(egui::Key::Escape)],
        false,
        false,
    );
    assert!(!response.menu_open, "Escape closes the display menu");
    assert_eq!(response.action, None);
}

#[test]
fn compact_display_menu_matches_main_menu() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let theme = Theme::light();
    run_frame(&ctx, &theme, Vec::new(), true, false);
    run_frame(&ctx, &theme, vec![key_event(egui::Key::Tab)], true, false);
    let (response, _) = run_frame(&ctx, &theme, vec![key_event(egui::Key::F10)], true, false);
    assert!(!response.menu_open, "plain F10 should not open the menu");
    let (response, _) = run_frame(
        &ctx,
        &theme,
        vec![key_event_with_modifiers(
            egui::Key::F10,
            egui::Modifiers::SHIFT,
        )],
        true,
        false,
    );
    assert!(response.menu_open, "Shift+F10 opens the display menu");
    let (_, update) = run_frame(&ctx, &theme, Vec::new(), true, true);
    let update = update.expect("accesskit tree update");
    let labels: Vec<&str> = update
        .nodes
        .iter()
        .filter_map(|(_, node)| node.label())
        .collect();
    assert!(labels.contains(&"Copy value"));
    assert!(labels.contains(&"Paste"));
    assert!(!labels.contains(&"Copy expression"));
    assert!(!labels.contains(&"Clear display"));
}

#[test]
fn paste_menu_item_tracks_empty_clipboard_paste_event() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let theme = Theme::light();
    let paste_event = |text: &str| vec![egui::Event::Paste(text.to_string())];
    run_frame(&ctx, &theme, paste_event("12"), false, false);
    assert!(clipboard_can_paste(&ctx));
    run_frame(&ctx, &theme, paste_event("  "), false, false);
    assert!(!clipboard_can_paste(&ctx));
    let (response, _) = run_frame(&ctx, &theme, Vec::new(), false, false);
    assert!(!response.menu_open);
    run_frame(&ctx, &theme, vec![key_event(egui::Key::Tab)], false, false);
    let (response, _) = run_frame(&ctx, &theme, vec![key_event(egui::Key::Menu)], false, false);
    assert!(response.menu_open);
    let (_, update) = run_frame(&ctx, &theme, Vec::new(), false, true);
    let update = update.expect("accesskit tree update");
    let paste_nodes: Vec<_> = update
        .nodes
        .iter()
        .filter(|(_, node)| node.label() == Some("Paste"))
        .collect();
    assert_eq!(paste_nodes.len(), 1);
    assert!(paste_nodes[0].1.is_disabled());
}
#[test]
fn long_error_text_shrinks_to_fit_without_changing_short_values() {
    let ctx = egui::Context::default();
    let mut short_size = 0.0;
    let mut error_fits = false;
    let mut error_size = 0.0;
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        let painter = ui.painter();
        short_size = fitted_result_font(painter, "0", DISPLAY_FONT_SIZE, 340.0).size;
        let font = fitted_result_font(painter, "Cannot divide by zero", DISPLAY_FONT_SIZE, 340.0);
        let galley = painter.layout_no_wrap(
            "Cannot divide by zero".to_owned(),
            font.clone(),
            egui::Color32::BLACK,
        );
        error_fits = galley.size().x <= 340.0;
        error_size = font.size;
    });
    output.textures_delta.clear();
    assert_eq!(short_size, DISPLAY_FONT_SIZE);
    assert!(error_fits);
    assert!(error_size < DISPLAY_FONT_SIZE);
    assert!(error_size >= MIN_DISPLAY_FONT_SIZE);
}
