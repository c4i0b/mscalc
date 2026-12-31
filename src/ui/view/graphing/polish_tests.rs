use eframe::egui;

use crate::calc::Graphing;
use crate::i18n::Language;
use crate::ui::theme::Theme;

use super::*;

fn frame_events(
    ctx: &egui::Context,
    graph: &mut Graphing,
    state: &mut GraphingUi,
    theme: &Theme,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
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
    output
}

fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

#[test]
fn empty_graph_opens_without_analysis_error_message() {
    let theme = Theme::light();
    let render_panel = |graph: &Graphing, state: &GraphingUi| {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            panels::analysis_panel(
                ui,
                egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(320.0, 48.0)),
                graph,
                state,
                &theme,
            );
        });
        output.textures_delta.clear();
        output.shapes.len()
    };
    let graph = Graphing::new();
    let state = GraphingUi::new(&graph);
    assert_eq!(render_panel(&graph, &state), 0);
    assert!(state.show_analysis);

    let mut graph = Graphing::new();
    graph.set_expression("x^2").unwrap();
    let state = GraphingUi::new(&graph);
    assert!(render_panel(&graph, &state) > 0);
}

#[test]
fn analysis_overlay_renders_at_360x540_and_escape_closes_it() {
    let ctx = egui::Context::default();
    let theme = Theme::light();
    let mut graph = Graphing::new();
    graph.set_expression("x^2 - 4").unwrap();
    let mut state = GraphingUi::new(&graph);
    state.open_analysis(0);
    let output = frame_events(&ctx, &mut graph, &mut state, &theme, Vec::new());
    assert!(!output.shapes.is_empty());
    assert_eq!(state.analysis_overlay, Some(0));
    frame_events(
        &ctx,
        &mut graph,
        &mut state,
        &theme,
        vec![key(egui::Key::Escape)],
    );
    assert_eq!(state.analysis_overlay, None);
}

#[test]
fn analysis_overlay_renders_implicit_curve_and_compact_panel_stays_usable() {
    let ctx = egui::Context::default();
    let theme = Theme::dark();
    let mut graph = Graphing::new();
    graph.set_expression("x^2 + y^2 = 1").unwrap();
    let mut state = GraphingUi::new(&graph);
    state.open_analysis(0);
    let output = frame_events(&ctx, &mut graph, &mut state, &theme, Vec::new());
    assert!(!output.shapes.is_empty());
    state.close_analysis();
    state.show_table = true;
    let output = frame_events(&ctx, &mut graph, &mut state, &theme, Vec::new());
    assert!(!output.shapes.is_empty());
}

#[test]
fn cached_ui_analysis_updates_after_expression_change() {
    let mut graph = Graphing::new();
    graph.set_expression("x^2 - 4").unwrap();
    let mut state = GraphingUi::new(&graph);
    let before = state.cached_analysis(&graph, 0).unwrap();
    assert_eq!(before.zeros.len(), 2);
    state.edit_row(&mut graph, 0, "x^2");
    let after = state.cached_analysis(&graph, 0).unwrap();
    assert_eq!(after.zeros.len(), 1);
    assert!(state.resolved_y_bounds(&graph).is_some());
}

#[test]
fn export_plot_bitmap_writes_png_and_reports_failures() {
    let mut graph = Graphing::new();
    graph.set_expression("x^2").unwrap();
    let mut state = GraphingUi::new(&graph);
    let theme = Theme::light();
    let path = std::env::temp_dir().join(format!("mscalc-ui-export-{}.png", std::process::id()));
    state.export_path = path.to_string_lossy().to_string();
    render::export_plot_bitmap(
        &graph,
        &mut state,
        egui::vec2(160.0, 120.0),
        &theme,
        Language::En,
    );
    assert!(
        state
            .export_status
            .as_deref()
            .is_some_and(|status| status.contains("Exported"))
    );
    let bytes = std::fs::read(&path).unwrap();
    assert!(bytes.starts_with(&[0x89, b'P', b'N', b'G']));
    let _ = std::fs::remove_file(&path);
    state.export_path = "   ".to_string();
    render::export_plot_bitmap(
        &graph,
        &mut state,
        egui::vec2(160.0, 120.0),
        &theme,
        Language::En,
    );
    assert!(
        state
            .export_status
            .as_deref()
            .is_some_and(|status| status.contains("failed"))
    );
}

#[test]
fn accessibility_labels_cover_analysis_export_and_per_row_controls() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let theme = Theme::light();
    let mut graph = Graphing::new();
    graph.set_expression("x^2").unwrap();
    let mut state = GraphingUi::new(&graph);
    state.open_analysis(0);
    let mut output = frame_events(&ctx, &mut graph, &mut state, &theme, Vec::new());
    let tree = output.platform_output.accesskit_update.take().unwrap();
    let labels: Vec<String> = tree
        .nodes
        .iter()
        .filter_map(|(_, node)| node.label().map(str::to_string))
        .collect();
    assert!(labels.iter().any(|label| label == "Back"));
    assert!(labels.iter().any(|label| label == "Close analysis"));

    state.close_analysis();
    state.tab = GraphTab::Keypad;
    let mut output = frame_events(&ctx, &mut graph, &mut state, &theme, Vec::new());
    let tree = output.platform_output.accesskit_update.take().unwrap();
    let labels: Vec<String> = tree
        .nodes
        .iter()
        .filter_map(|(_, node)| node.label().map(str::to_string))
        .collect();
    assert!(labels.iter().any(|label| label == "Analyze equation"));

    let mut state = GraphingUi::new(&graph);
    let mut output = frame_events(&ctx, &mut graph, &mut state, &theme, Vec::new());
    let tree = output.platform_output.accesskit_update.take().unwrap();
    let labels: Vec<String> = tree
        .nodes
        .iter()
        .filter_map(|(_, node)| node.label().map(str::to_string))
        .collect();
    assert!(labels.iter().any(|label| label == "Save PNG…"));
    assert!(!labels.iter().any(|label| label == "Export PNG"));
}
