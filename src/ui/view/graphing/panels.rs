use eframe::egui;

use crate::calc::Graphing;
use crate::calc::graphing::{
    GRAPH_KEYPAD, GraphKeyAction, GraphKeyKind, format_coordinate, format_row,
    table_rows_in_viewport,
};
use crate::i18n::{graphing_error_message_label, graphing_table_rows_label, graphing_text};
use crate::ui::theme::Theme;
use crate::ui::view::widgets::label_button;
use crate::ui::view::{ButtonKind, KEY_SPACING, active_language};

use super::GraphingUi;
use super::analysis_view::zero_summary;
use super::render::icon_button;
use super::widgets::area;

pub(super) fn keypad(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    theme: &Theme,
    size: egui::Vec2,
) -> Option<GraphKeyAction> {
    if size.x <= 1.0 || size.y <= 1.0 {
        return None;
    }
    area(ui, rect, "graph-keypad", |ui| {
        ui.spacing_mut().item_spacing = egui::vec2(KEY_SPACING, KEY_SPACING);
        let mut action = None;
        egui::Grid::new("graph-keypad-grid").show(ui, |ui| {
            for row in GRAPH_KEYPAD {
                for key in row {
                    let kind = match key.kind {
                        GraphKeyKind::Digit => ButtonKind::Key,
                        GraphKeyKind::Function => ButtonKind::Function,
                        GraphKeyKind::Operator => ButtonKind::Operator,
                        GraphKeyKind::Accent => ButtonKind::Accent,
                    };
                    if label_button(ui, key.label, kind, theme, size, true) {
                        action = Some(key.action);
                    }
                }
                ui.end_row();
            }
        });
        action
    })
    .flatten()
}

pub(super) fn graph_table(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    graph: &Graphing,
    state: &mut GraphingUi,
    theme: &Theme,
) {
    let language = active_language(ui.ctx());
    area(ui, rect, "graph-table", |ui| {
        ui.spacing_mut().item_spacing = egui::vec2(4.0, 1.0);
        ui.horizontal(|ui| {
            let fewer = graphing_text(language, "Fewer table rows");
            if icon_button(ui, "−", fewer, theme, egui::vec2(22.0, 20.0)) {
                state.adjust_table_rows(-1);
            }
            ui.label(graphing_table_rows_label(language, state.table_rows));
            let more = graphing_text(language, "More table rows");
            if icon_button(ui, "+", more, theme, egui::vec2(22.0, 20.0)) {
                state.adjust_table_rows(1);
            }
        });
        let rows = table_rows_in_viewport(graph, state.viewport, state.table_rows);
        let header = if graph.is_implicit(state.active_row()) {
            "x                    y"
        } else {
            "x                    f(x)"
        };
        let scroll_id = crate::ui::view::widgets::scroll_session_id(ui.ctx(), "graph-table-scroll");
        egui::ScrollArea::vertical()
            .id_salt(scroll_id)
            .show(ui, |ui| {
                ui.strong(header);
                for row in &rows {
                    let (x, y) = format_row(row);
                    ui.monospace(format!("{x:<20} {y}"));
                }
            });
    });
}

pub(super) fn analysis_panel(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    graph: &Graphing,
    state: &GraphingUi,
    theme: &Theme,
) {
    if graph.expression().trim().is_empty() {
        return;
    }
    let language = active_language(ui.ctx());
    let active = state.active_row();
    let analysis = state.cached_analysis(graph, active);
    area(ui, rect, "graph-analysis", |ui| {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 1.0);
        let Some(analysis) = analysis else {
            return;
        };
        let label = |text: String| {
            egui::RichText::new(text)
                .size(10.5)
                .color(theme.expression_text)
        };
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(graphing_text(language, "Analysis"))
                    .size(10.5)
                    .strong()
                    .color(theme.key_text),
            );
            if let Some(op) = analysis.comparison {
                ui.label(label(format!(
                    "{} {}",
                    graphing_text(language, "Inequality"),
                    op.label()
                )));
            } else {
                let intercepted = zero_summary(&analysis.y_intercepts);
                let zeros = zero_summary(&analysis.zeros);
                ui.label(label(format!(
                    "{}: {intercepted}",
                    graphing_text(language, "y-int")
                )));
                ui.label(label(format!(
                    "{}: {zeros}",
                    graphing_text(language, "zeros")
                )));
            }
        });
        ui.horizontal(|ui| {
            let min = analysis
                .sampled_min
                .map(format_coordinate)
                .unwrap_or_else(|| "—".to_string());
            let max = analysis
                .sampled_max
                .map(format_coordinate)
                .unwrap_or_else(|| "—".to_string());
            ui.label(label(format!("{}: {min}", graphing_text(language, "min"))));
            ui.label(label(format!("{}: {max}", graphing_text(language, "max"))));
            if analysis.implicit {
                ui.label(label(graphing_text(language, "Implicit").to_string()));
            } else if let Some(error) = &analysis.error {
                ui.label(
                    egui::RichText::new(graphing_error_message_label(
                        language,
                        "Invalid expression",
                        error,
                    ))
                    .size(10.0)
                    .color(ui.visuals().error_fg_color),
                );
            } else {
                ui.label(label(format!(
                    "{}: {}",
                    graphing_text(language, "undefined"),
                    analysis.undefined_count
                )));
            }
        });
    });
}
