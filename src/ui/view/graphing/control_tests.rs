use eframe::egui;

use crate::calc::graphing::{GraphKeyAction, GraphTab, OperatorMenu};
use crate::ui::theme::Theme;

use super::*;

#[test]
fn custom_graph_controls_are_keyboard_focusable_and_activate() {
    let key = |key: egui::Key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let theme = Theme::light();

    let menu_ctx = egui::Context::default();
    let mut menu_activated = false;
    let mut menu_frame = |events| {
        let input = egui::RawInput {
            events,
            ..egui::RawInput::default()
        };
        let mut output = menu_ctx.run_ui(input, |ui| {
            if render::menu_item(ui, "sin", &theme, 80.0) {
                menu_activated = true;
            }
        });
        output.textures_delta.clear();
    };
    menu_frame(Vec::new());
    menu_frame(vec![key(egui::Key::Tab)]);
    menu_frame(vec![key(egui::Key::Enter)]);
    assert!(menu_activated, "Enter should activate a focused menu item");

    let icon_ctx = egui::Context::default();
    let mut icon_activated = false;
    let mut icon_frame = |events| {
        let input = egui::RawInput {
            events,
            ..egui::RawInput::default()
        };
        let mut output = icon_ctx.run_ui(input, |ui| {
            if render::icon_button(ui, "←", "Cursor left", &theme, egui::vec2(24.0, 24.0)) {
                icon_activated = true;
            }
        });
        output.textures_delta.clear();
    };
    icon_frame(Vec::new());
    icon_frame(vec![key(egui::Key::Tab)]);
    icon_frame(vec![key(egui::Key::Enter)]);
    assert!(
        icon_activated,
        "Enter should activate the focused icon button"
    );
}

#[test]
fn keypad_and_tabs_activate_from_keyboard() {
    let ctx = egui::Context::default();
    let theme = Theme::light();
    let graph = Graphing::new();
    let mut state = GraphingUi::new(&graph);
    state.tab = GraphTab::Graph;
    let key = |key: egui::Key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let mut frame = |events| {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(360.0, 540.0),
            )),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            widgets::compact_tabs(
                ui,
                egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(350.0, 32.0)),
                &mut state,
                &theme,
            );
        });
        output.textures_delta.clear();
    };
    frame(Vec::new());
    frame(vec![key(egui::Key::Tab)]);
    frame(vec![key(egui::Key::Tab)]);
    frame(vec![key(egui::Key::Space)]);
    assert_eq!(state.tab, GraphTab::Keypad);

    let keypad_ctx = egui::Context::default();
    let mut keypad_action = None;
    let mut keypad_frame = |events: Vec<egui::Event>| {
        let input = egui::RawInput {
            events,
            ..egui::RawInput::default()
        };
        let mut output = keypad_ctx.run_ui(input, |ui| {
            keypad_action = panels::keypad(
                ui,
                egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(350.0, 280.0)),
                &theme,
                egui::vec2(64.0, 38.0),
            );
        });
        output.textures_delta.clear();
    };
    keypad_frame(Vec::new());
    keypad_frame(vec![key(egui::Key::Tab)]);
    keypad_frame(vec![key(egui::Key::Enter)]);
    assert_eq!(keypad_action, Some(GraphKeyAction::Insert("sin(")));
}

#[test]
fn operator_flyout_menu_trigger_is_accessible_and_dismisses_with_escape() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let theme = Theme::light();
    let input = egui::RawInput::default();
    let mut output = ctx.run_ui(input, |ui| {
        let _ = render::menu_trigger_button(
            ui,
            "Trig ▾",
            "Trig",
            false,
            &theme,
            egui::vec2(80.0, 24.0),
        );
    });
    let tree = output.platform_output.accesskit_update.take().unwrap();
    output.textures_delta.clear();
    assert!(tree.nodes.iter().any(|(_, node)| {
        node.role() == egui::Role::Button
            && node.label() == Some("Trig")
            && node.is_expanded() == Some(false)
    }));

    let key = |key: egui::Key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };

    let trigger_ctx = egui::Context::default();
    let mut trigger_activated = false;
    let mut trigger_frame = |events| {
        let input = egui::RawInput {
            events,
            ..egui::RawInput::default()
        };
        let mut output = trigger_ctx.run_ui(input, |ui| {
            let (activated, _) = render::menu_trigger_button(
                ui,
                "Trig ▾",
                "Trig",
                false,
                &theme,
                egui::vec2(80.0, 24.0),
            );
            if activated {
                trigger_activated = true;
            }
        });
        output.textures_delta.clear();
    };
    trigger_frame(Vec::new());
    trigger_frame(vec![key(egui::Key::Tab)]);
    trigger_frame(vec![key(egui::Key::Enter)]);
    assert!(trigger_activated, "Enter should activate the menu trigger");

    let flyout_ctx = egui::Context::default();
    let mut graph = Graphing::new();
    let mut state = GraphingUi::new(&graph);
    state.flyout = Some(OperatorMenu::Trig);
    flyout_frame(&flyout_ctx, &mut graph, &mut state, &theme, Vec::new());
    assert_eq!(state.flyout, Some(OperatorMenu::Trig));
    flyout_frame(
        &flyout_ctx,
        &mut graph,
        &mut state,
        &theme,
        vec![key(egui::Key::Escape)],
    );
    assert_eq!(state.flyout, None);
}

fn flyout_frame(
    ctx: &egui::Context,
    graph: &mut Graphing,
    state: &mut GraphingUi,
    theme: &Theme,
    events: Vec<egui::Event>,
) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(360.0, 540.0),
        )),
        events,
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| {
        show(ui, graph, state, theme);
    });
    output.textures_delta.clear();
}

#[test]
fn escape_exits_active_tracing_from_the_plot() {
    let ctx = egui::Context::default();
    let theme = Theme::light();
    let mut graph = Graphing::new();
    graph.set_expression("x^2").unwrap();
    let mut state = GraphingUi::new(&graph);
    state.tracing = true;
    state.set_trace_point(0.5, 0.5);
    let key = |key: egui::Key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let mut frame = |events| {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(360.0, 540.0),
            )),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            show(ui, &mut graph, &mut state, &theme);
        });
        output.textures_delta.clear();
    };
    frame(Vec::new());
    frame(vec![key(egui::Key::Escape)]);
    assert!(!state.tracing);
    assert!(state.trace.is_none());
}
