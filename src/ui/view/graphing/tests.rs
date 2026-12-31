use super::*;
use crate::calc::AngleUnit;
use crate::calc::graphing::{Viewport, YRange, format_coordinate};
use crate::ui::theme::Theme;
use eframe::egui;

fn render(width: f32, height: f32, tab: GraphTab) {
    let ctx = egui::Context::default();
    let mut graph = Graphing::new();
    let mut state = GraphingUi::new(&graph);
    state.tab = tab;
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(width, height),
        )),
        ..Default::default()
    };
    let theme = Theme::light();
    let mut output = ctx.run_ui(input, |ui| {
        show(ui, &mut graph, &mut state, &theme);
    });
    output.textures_delta.clear();
}

#[test]
fn show_renders_compact_tabs_and_wide_layout_without_panicking() {
    render(350.0, 482.0, GraphTab::Graph);
    render(350.0, 482.0, GraphTab::Keypad);
    render(360.0, 540.0, GraphTab::Graph);
    render(799.0, 600.0, GraphTab::Graph);
    render(800.0, 600.0, GraphTab::Graph);
    render(900.0, 600.0, GraphTab::Graph);
}

#[test]
fn show_renders_equations_options_palette_and_tracing_overlays() {
    let ctx = egui::Context::default();
    let mut graph = Graphing::new();
    graph.set_expression("x^2").unwrap();
    graph.add_equation("2x").unwrap();
    graph.set_equation_color(1, 3);
    let mut state = GraphingUi::new(&graph);
    state.show_options = true;
    state.color_picker = Some(1);
    state.tracing = true;
    state.set_trace_point(0.4, 0.6);
    state.show_table = true;
    state.show_analysis = true;
    let theme = Theme::dark();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(900.0, 600.0),
        )),
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| {
        show(ui, &mut graph, &mut state, &theme);
    });
    output.textures_delta.clear();
    assert!(!output.shapes.is_empty());
    state.flyout = Some(crate::calc::graphing::OperatorMenu::Func);
    state.tab = GraphTab::Keypad;
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(360.0, 540.0),
        )),
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| {
        show(ui, &mut graph, &mut state, &theme);
    });
    output.textures_delta.clear();
    assert!(!output.shapes.is_empty());
}

#[test]
fn ui_edit_row_focus_errors_and_max_limit() {
    use crate::calc::graphing::MAX_EQUATIONS;
    let mut graph = Graphing::new();
    graph.set_expression("x").unwrap();
    let mut state = GraphingUi::new(&graph);
    assert_eq!(state.row_expressions(), &["x".to_string()]);
    assert!(state.edit_row(&mut graph, 0, "2+").is_some());
    assert!(state.error.is_some());
    assert_eq!(graph.expression(), "x");
    assert!(state.edit_row(&mut graph, 0, "x^2").is_none());
    assert_eq!(state.row_errors()[0], None);
    for _ in 1..MAX_EQUATIONS {
        state.add_equation(&mut graph);
    }
    assert_eq!(graph.equation_count(), MAX_EQUATIONS);
    state.add_equation(&mut graph);
    assert_eq!(graph.equation_count(), MAX_EQUATIONS);
    state.focus_row(&mut graph, 0);
    assert_eq!(state.active_row(), 0);
    assert_eq!(state.input, "x^2");
}

#[test]
fn ui_two_dimensional_range_application_preserves_manual_y() {
    let graph = Graphing::new();
    let mut state = GraphingUi::new(&graph);
    state.x_min_text = "-2".to_string();
    state.x_max_text = "4".to_string();
    state.apply_range();
    assert_eq!(
        (state.viewport.x_min(), state.viewport.x_max()),
        (-2.0, 4.0)
    );
    state.y_min_text = "-3".to_string();
    state.y_max_text = "5".to_string();
    state.apply_y_range();
    assert_eq!(state.y_range.bounds(), Some((-3.0, 5.0)));
    state.x_min_text = "0".to_string();
    state.x_max_text = "8".to_string();
    state.apply_range();
    assert_eq!((state.viewport.x_min(), state.viewport.x_max()), (0.0, 8.0));
    assert_eq!(state.viewport.y_range().bounds(), Some((-3.0, 5.0)));
    state.reset_view();
    assert!(state.viewport.is_y_auto());
    assert_eq!(
        (state.viewport.x_min(), state.viewport.x_max()),
        (-10.0, 10.0)
    );
}

#[test]
fn y_range_validation_and_reset_keep_auto_as_default() {
    let mut graph = Graphing::new();
    let mut ui = GraphingUi::new(&graph);
    assert!(ui.y_range.is_auto());
    assert_eq!(ui.y_min_text, "");
    assert_eq!(ui.y_max_text, "");
    ui.y_min_text = "2".to_string();
    ui.y_max_text = "1".to_string();
    ui.apply_y_range();
    assert!(ui.y_range.is_auto());
    assert!(
        ui.y_range_error
            .as_deref()
            .is_some_and(|e| e.contains("y-min"))
    );
    ui.y_min_text = "-2".to_string();
    ui.y_max_text = "2".to_string();
    ui.apply_y_range();
    assert_eq!(ui.y_range.bounds(), Some((-2.0, 2.0)));
    assert!(ui.y_range_error.is_none());
    ui.reset_y_range();
    assert!(ui.y_range.is_auto());
    assert!(ui.y_min_text.is_empty());
    assert!(ui.y_max_text.is_empty());
    ui.apply_y_range();
    assert!(ui.y_range_error.is_some());
    graph.set_angle_unit(crate::calc::AngleUnit::Degrees);
    graph.set_expression("sin(90)").unwrap();
    assert!((graph.evaluate(0.0).unwrap() - 1.0).abs() < 1e-9);
}

#[test]
fn cursor_table_and_display_settings_update_pure_state() {
    let mut graph = Graphing::new();
    graph.set_expression("x^2").unwrap();
    let mut ui = GraphingUi::new(&graph);
    assert_eq!(ui.editor.cursor(), 3);
    ui.apply_key(&mut graph, GraphKeyAction::Clear);
    for token in ["1", "+", "2"] {
        ui.apply_key(&mut graph, GraphKeyAction::Insert(token));
    }
    ui.set_cursor(1);
    ui.apply_key(&mut graph, GraphKeyAction::Insert("0"));
    assert_eq!(ui.input, "10+2");
    assert_eq!(graph.expression(), "10+2");
    assert_eq!(ui.editor.cursor(), 2);
    ui.move_cursor(-2);
    assert_eq!(ui.editor.cursor(), 0);
    ui.move_cursor(2);
    ui.apply_key(&mut graph, GraphKeyAction::Backspace);
    assert_eq!(ui.input, "1+2");
    ui.set_table_rows(5);
    assert_eq!(ui.table_rows, 5);
    ui.adjust_table_rows(1000);
    assert_eq!(ui.table_rows, crate::calc::graphing::MAX_TABLE_ROWS);
    graph.set_plot_theme(crate::calc::graphing::PlotTheme::Dark);
    assert!(graph.plot_theme().is_dark(false));
    graph.toggle_grid();
    assert!(!graph.show_grid());
}

#[test]
fn show_renders_manual_y_range_and_open_flyout() {
    let ctx = egui::Context::default();
    let mut graph = Graphing::new();
    let mut state = GraphingUi::new(&graph);
    state.y_min_text = "-2".to_string();
    state.y_max_text = "2".to_string();
    state.apply_y_range();
    state.flyout = Some(crate::calc::graphing::OperatorMenu::Trig);
    state.tab = GraphTab::Keypad;
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(360.0, 540.0),
        )),
        ..Default::default()
    };
    let theme = Theme::light();
    let mut output = ctx.run_ui(input, |ui| {
        show(ui, &mut graph, &mut state, &theme);
    });
    output.textures_delta.clear();
    assert!(!output.shapes.is_empty());
}

#[test]
fn selection_sync_inserts_at_cursor_and_replaces_selection() {
    let mut graph = Graphing::new();
    let mut ui = GraphingUi::new(&graph);
    ui.input = "x+1".to_string();
    ui.apply_input(&mut graph);
    ui.sync_selection(2, 2);
    assert_eq!(ui.editor.cursor(), 2);
    assert_eq!(ui.selection(), None);
    ui.apply_key(&mut graph, GraphKeyAction::Insert("2"));
    assert_eq!(ui.input, "x+21");
    assert_eq!(ui.editor.cursor(), 3);
    ui.sync_selection(0, 1);
    assert_eq!(ui.selection(), Some((0, 1)));
    ui.apply_key(&mut graph, GraphKeyAction::Insert("3"));
    assert_eq!(ui.input, "3+21");
    assert_eq!(ui.editor.cursor(), 1);
    assert_eq!(ui.selection(), None);
    ui.input = "2*3".to_string();
    ui.sync_selection(1, 1);
    ui.apply_input(&mut graph);
    assert_eq!(ui.editor.cursor(), 1);
    assert_eq!(ui.selection(), None);
}

#[test]
fn y_placeholders_show_live_resolved_bounds_and_reset_clears_override() {
    let mut graph = Graphing::new();
    graph.set_expression("x^2").unwrap();
    let mut ui = GraphingUi::new(&graph);
    let auto_bounds = ui.resolved_y_bounds(&graph).unwrap();
    assert_eq!(
        ui.y_placeholders(&graph),
        (
            format_coordinate(auto_bounds.0),
            format_coordinate(auto_bounds.1)
        )
    );
    let before = ui.y_placeholders(&graph);
    graph.set_expression("2x").unwrap();
    let after = ui.y_placeholders(&graph);
    assert_ne!(before, after);
    assert_eq!(after, {
        let bounds = ui.resolved_y_bounds(&graph).unwrap();
        (format_coordinate(bounds.0), format_coordinate(bounds.1))
    });
    ui.y_min_text = "-2".to_string();
    ui.y_max_text = "2".to_string();
    ui.apply_y_range();
    assert_eq!(ui.y_range.bounds(), Some((-2.0, 2.0)));
    assert_eq!(
        ui.y_placeholders(&graph),
        ("-2".to_string(), "2".to_string())
    );
    ui.y_min_text = "2".to_string();
    ui.apply_y_range();
    assert!(ui.y_range_error.is_some());
    ui.reset_y_range();
    assert!(ui.y_range.is_auto());
    assert!(ui.y_min_text.is_empty());
    assert!(ui.y_max_text.is_empty());
    assert!(ui.y_range_error.is_none());
    let reset_bounds = ui.resolved_y_bounds(&graph).unwrap();
    assert_eq!(
        reset_bounds,
        crate::calc::graphing::resolved_y_range(&graph, ui.viewport, YRange::Auto,).unwrap()
    );
}

fn editor_frame(
    ctx: &egui::Context,
    graph: &mut Graphing,
    state: &mut GraphingUi,
    theme: &Theme,
    events: Vec<egui::Event>,
) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(360.0, 200.0),
        )),
        events,
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| {
        widgets::sync_editor_state(ui.ctx(), state);
        let mut graph_ctx = Ctx {
            graph,
            state,
            theme,
        };
        widgets::equation_input(
            ui,
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(350.0, 36.0)),
            &mut graph_ctx,
        );
        widgets::sync_editor_state(ui.ctx(), state);
    });
    output.textures_delta.clear();
}

#[test]
fn equation_input_tracks_text_edit_cursor_and_selection_changes() {
    let ctx = egui::Context::default();
    let mut graph = Graphing::new();
    graph.set_expression("x+1").unwrap();
    let mut state = GraphingUi::new(&graph);
    let theme = Theme::light();
    let key = |key: egui::Key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    editor_frame(&ctx, &mut graph, &mut state, &theme, Vec::new());
    assert_eq!(state.editor.cursor(), 3);
    editor_frame(
        &ctx,
        &mut graph,
        &mut state,
        &theme,
        vec![key(egui::Key::Tab)],
    );
    editor_frame(
        &ctx,
        &mut graph,
        &mut state,
        &theme,
        vec![key(egui::Key::ArrowLeft)],
    );
    assert_eq!(state.editor.cursor(), 2);
    state.apply_key(&mut graph, GraphKeyAction::Insert("2"));
    assert_eq!(state.input, "x+21");
    assert_eq!(graph.expression(), "x+21");

    let shift_key = |key: egui::Key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::SHIFT,
    };
    state.input = "x+1".to_string();
    state.apply_input(&mut graph);
    state.sync_selection(3, 3);
    editor_frame(&ctx, &mut graph, &mut state, &theme, Vec::new());
    editor_frame(
        &ctx,
        &mut graph,
        &mut state,
        &theme,
        vec![shift_key(egui::Key::ArrowLeft)],
    );
    assert_eq!(state.selection(), Some((2, 3)));
    state.apply_key(&mut graph, GraphKeyAction::Insert("9"));
    assert_eq!(state.input, "x+9");
    assert_eq!(graph.expression(), "x+9");
}

#[test]
fn analysis_panel_renders_for_active_expression() {
    let ctx = egui::Context::default();
    let mut graph = Graphing::new();
    graph.set_expression("x^2 - 4").unwrap();
    let mut state = GraphingUi::new(&graph);
    let theme = Theme::light();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(360.0, 540.0),
        )),
        ..Default::default()
    };
    assert!(state.show_analysis);
    let mut output = ctx.run_ui(input, |ui| {
        show(ui, &mut graph, &mut state, &theme);
    });
    output.textures_delta.clear();
    assert!(!output.shapes.is_empty());
    state.show_analysis = false;
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(360.0, 540.0),
        )),
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| {
        show(ui, &mut graph, &mut state, &theme);
    });
    output.textures_delta.clear();
    assert!(!output.shapes.is_empty());
}

#[test]
fn ui_two_dimensional_pan_zoom_reset_and_trace_state() {
    let mut graph = Graphing::new();
    graph.set_expression("x").unwrap();
    graph.add_equation("-x").unwrap();
    let mut ui = GraphingUi::new(&graph);
    ui.zoom_at(&graph, 0.5, 0.25, 0.25);
    assert!(ui.viewport.span() < 20.0);
    assert!(!ui.viewport.is_y_auto());
    assert!(ui.y_min_text.parse::<f64>().is_ok());
    ui.pan_pixels(&graph, 100.0, 20.0, 400.0, 300.0);
    assert!(ui.y_range.bounds().is_some());
    ui.reset_view();
    assert!(ui.viewport.is_y_auto());
    assert_eq!(ui.viewport, Viewport::default());
    ui.toggle_trace();
    assert!(ui.tracing);
    assert!(ui.trace.is_some());
    ui.set_trace_point(0.5, 0.5);
    let result = ui.trace_result(&graph).unwrap();
    assert!(result.curve().is_some());
    ui.move_trace_2d(1, 0, false);
    ui.move_trace_2d(0, 1, true);
    ui.exit_trace();
    assert!(!ui.tracing);
    assert!(ui.trace.is_none());
}

#[test]
fn ui_per_row_color_visibility_max_and_options_persist() {
    use crate::calc::graphing::{GraphSettings, LineThickness, PlotTheme};
    let mut graph = Graphing::new();
    graph.set_expression("x").unwrap();
    let mut ui = GraphingUi::new(&graph);
    for _ in 1..14 {
        graph.add_equation("x").unwrap();
    }
    assert!(!graph.can_add_equation());
    assert!(graph.set_equation_color(1, 1));
    assert!(graph.toggle_equation_visibility(1));
    assert!(!graph.is_equation_visible(1));
    ui.cycle_plot_theme(&mut graph);
    assert_eq!(graph.plot_theme(), PlotTheme::Light);
    ui.cycle_line_thickness(&mut graph);
    assert_eq!(graph.line_thickness(), LineThickness::Thick);
    ui.set_angle_unit(&mut graph, AngleUnit::Gradians);
    assert_eq!(graph.angle_unit(), AngleUnit::Gradians);
    let settings = graph.settings();
    let text = settings.to_settings_text();
    assert_eq!(GraphSettings::from_settings_text(&text).unwrap(), settings);
}

#[test]
fn ui_y_range_cursor_and_table_state_work() {
    let mut graph = Graphing::new();
    let mut ui = GraphingUi::new(&graph);
    ui.y_min_text = "-2".to_string();
    ui.y_max_text = "2".to_string();
    ui.apply_y_range();
    assert_eq!(ui.y_range.bounds(), Some((-2.0, 2.0)));
    ui.reset_y_range();
    assert!(ui.y_range.is_auto());
    ui.apply_key(&mut graph, GraphKeyAction::Clear);
    ui.apply_key(&mut graph, GraphKeyAction::Insert("2+"));
    ui.set_cursor(0);
    ui.apply_key(&mut graph, GraphKeyAction::Insert("1"));
    assert_eq!(ui.input, "12+");
    ui.set_table_rows(5);
    assert_eq!(ui.table_rows, 5);
}
#[test]
fn ui_range_and_trace_state_stay_consistent() {
    let g = Graphing::new();
    let mut ui = GraphingUi::new(&g);
    ui.x_min_text = "4".to_string();
    ui.x_max_text = "2".to_string();
    ui.apply_range();
    assert!(ui.range_error.is_some());
    assert_eq!(ui.viewport, Viewport::default());
    ui.x_min_text = "-1".to_string();
    ui.x_max_text = "1".to_string();
    ui.apply_range();
    assert!(ui.range_error.is_none());
    assert_eq!(ui.viewport.x_min(), -1.0);
    ui.set_trace_fraction(0.5);
    ui.move_trace(1);
    assert!(ui.trace.unwrap().fraction() > 0.5);
}
