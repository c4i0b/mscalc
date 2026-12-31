use eframe::egui;

use crate::calc::Graphing;
use crate::calc::graphing::{GraphKeyAction, GraphLayout, GraphTab, LayoutRect, LayoutSize};

use super::super::theme::Theme;
use super::widgets::apply_controls;

mod analysis_view;
mod buttons;
mod equations;
mod export_ui;
mod overlays;
mod panels;
mod plot_view;
mod render;
mod state;
mod widgets;

pub use state::GraphingUi;

pub(super) struct Ctx<'a> {
    pub graph: &'a mut Graphing,
    pub state: &'a mut GraphingUi,
    pub theme: &'a Theme,
}

pub(super) fn display_text(state: &GraphingUi) -> String {
    state.input.clone()
}

pub(super) fn show(ui: &mut egui::Ui, graph: &mut Graphing, state: &mut GraphingUi, theme: &Theme) {
    apply_controls(ui, theme);
    let available = ui.available_size();
    let full = ui.available_rect_before_wrap();
    if available.x <= 1.0 || available.y <= 1.0 {
        return;
    }
    ui.allocate_rect(full, egui::Sense::hover());
    let tab = state.tab;
    let size = LayoutSize {
        width: available.x as f64,
        height: available.y as f64,
    };
    let layout = GraphLayout::compute(size, tab);
    let abs = |r: LayoutRect| {
        let min = full.min + egui::vec2(r.x as f32, r.y as f32);
        egui::Rect::from_min_size(min, egui::vec2(r.width as f32, r.height as f32))
    };
    if let Some(tabs) = layout.tabs {
        widgets::compact_tabs(ui, abs(tabs), state, theme);
    }
    let keys = egui::vec2(
        layout.key_button_width as f32,
        layout.key_button_height as f32,
    );
    let graph_visible = !layout.compact || tab == GraphTab::Graph;
    let panel_visible = !layout.compact || tab == GraphTab::Keypad;
    if graph_visible {
        if layout.compact {
            let mut ctx = Ctx {
                graph: &mut *graph,
                state: &mut *state,
                theme,
            };
            widgets::equation_input(ui, abs(layout.input), &mut ctx);
            widgets::operator_bar(ui, abs(layout.operators), &mut ctx);
        }
        plot_view::plot_area(ui, abs(layout.plot), graph, state, theme);
        if !layout.compact {
            let panel = abs(layout.panel);
            let stroke = egui::Stroke::new(1.0, theme.border);
            ui.painter()
                .line_segment([panel.left_top(), panel.left_bottom()], stroke);
        }
    }
    if panel_visible {
        let mut ctx = Ctx {
            graph,
            state,
            theme,
        };
        equations::equation_list(ui, abs(layout.equations), &mut ctx);
        widgets::equation_input(ui, abs(layout.input), &mut ctx);
        widgets::operator_bar(ui, abs(layout.operators), &mut ctx);
        if let Some(action) = panels::keypad(ui, abs(layout.keypad), theme, keys) {
            let submit = action == GraphKeyAction::Submit;
            ctx.state.apply_key(ctx.graph, action);
            if layout.compact && submit && ctx.state.error.is_none() {
                ctx.state.tab = GraphTab::Graph;
            }
        }
    }
    widgets::sync_editor_state(ui.ctx(), state);
    let language = super::active_language(ui.ctx());
    export_ui::update_save_dialog(graph, state, theme, language);
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod control_tests;

#[cfg(test)]
mod polish_tests;
