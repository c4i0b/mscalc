use eframe::egui;

use crate::calc::Graphing;
use crate::calc::graphing::scroll_zoom_factor;

use crate::ui::theme::Theme;

use super::{Ctx, GraphingUi, analysis_view, overlays, panels, render};

pub(super) fn plot_area(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    graph: &mut Graphing,
    state: &mut GraphingUi,
    theme: &Theme,
) {
    if rect.width() <= 1.0 || rect.height() <= 1.0 {
        return;
    }
    if state.analysis_overlay.is_some() {
        analysis_view::analysis_overlay(ui, rect, graph, state, theme);
        return;
    }
    let analysis_height = if state.show_analysis && !graph.expression().trim().is_empty() {
        (rect.height() * 0.14)
            .clamp(38.0, 54.0)
            .min((rect.height() * 0.25).max(0.0))
    } else {
        0.0
    };
    let table_height = if state.show_table {
        (rect.height() * 0.32)
            .clamp(64.0, 140.0)
            .min((rect.height() - 60.0 - analysis_height).max(0.0))
    } else {
        0.0
    };
    let analysis_gap = if analysis_height > 0.0 { 4.0 } else { 0.0 };
    let table_gap = if table_height > 0.0 { 4.0 } else { 0.0 };
    let plot_height =
        (rect.height() - analysis_height - table_height - analysis_gap - table_gap).max(0.0);
    let plot = egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), plot_height));
    plot_widget(ui, plot, graph, state, theme);
    let mut next_y = plot.bottom();
    if analysis_height > 0.0 {
        next_y += analysis_gap;
        let height = analysis_height.min((rect.bottom() - next_y).max(0.0));
        let analysis = egui::Rect::from_min_size(
            egui::pos2(rect.left(), next_y),
            egui::vec2(rect.width(), height),
        );
        if height > 1.0 {
            panels::analysis_panel(ui, analysis, graph, state, theme);
            next_y = analysis.bottom();
        }
    }
    if table_height > 0.0 {
        next_y += table_gap;
        let height = table_height.min((rect.bottom() - next_y).max(0.0));
        let table = egui::Rect::from_min_size(
            egui::pos2(rect.left(), next_y),
            egui::vec2(rect.width(), height),
        );
        if height > 1.0 {
            panels::graph_table(ui, table, graph, state, theme);
        }
    }
}

pub(super) fn plot_widget(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    graph: &mut Graphing,
    state: &mut GraphingUi,
    theme: &Theme,
) {
    if rect.width() <= 1.0 || rect.height() <= 1.0 {
        return;
    }
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .id_salt("graph-plot")
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    let error_color = child.visuals().error_fg_color;
    let sense = egui::Sense::click_and_drag();
    let (plot, response) = child.allocate_exact_size(rect.size(), sense);
    state.last_plot_size = plot.size();
    if response.clicked() {
        response.request_focus();
    }
    if response.dragged() {
        let delta = response.drag_delta();
        if delta.x != 0.0 || delta.y != 0.0 {
            state.pan_pixels(
                graph,
                delta.x as f64,
                delta.y as f64,
                plot.width() as f64,
                plot.height() as f64,
            );
        }
    }
    let pointer = response.hover_pos().filter(|pos| plot.contains(*pos));
    let pointer_fractions = pointer.map(|pos| {
        (
            ((pos.x - plot.left()) / plot.width().max(1.0)) as f64,
            ((pos.y - plot.top()) / plot.height().max(1.0)) as f64,
        )
    });
    if response.hovered() {
        let scroll = child.input(|input| input.smooth_scroll_delta.y) as f64;
        if let Some(factor) = scroll_zoom_factor(scroll) {
            let (fx, fy) = pointer_fractions.unwrap_or((0.5, 0.5));
            state.zoom_at(graph, factor, fx, fy);
        }
    }
    if state.tracing
        && let Some((fx, fy)) = pointer_fractions
    {
        let moved = child.input(|input| input.pointer.delta() != egui::Vec2::ZERO);
        if moved || state.trace.is_none() || response.clicked() {
            state.set_trace_point(fx, fy);
        }
    }
    let global_escape = child.input(|input| input.key_pressed(egui::Key::Escape));
    if global_escape {
        state.exit_trace();
        state.show_options = false;
        state.flyout = None;
        state.color_picker = None;
    }
    if response.has_focus() {
        let (left, right, up, down, escape, zoom_in, zoom_out, reset, fine) =
            child.input(|input| {
                let command = input.modifiers.ctrl || input.modifiers.command;
                (
                    input.key_pressed(egui::Key::ArrowLeft),
                    input.key_pressed(egui::Key::ArrowRight),
                    input.key_pressed(egui::Key::ArrowUp),
                    input.key_pressed(egui::Key::ArrowDown),
                    input.key_pressed(egui::Key::Escape),
                    command
                        && (input.key_pressed(egui::Key::Plus)
                            || input.key_pressed(egui::Key::Equals)),
                    command && input.key_pressed(egui::Key::Minus),
                    command && input.key_pressed(egui::Key::Num0),
                    input.modifiers.shift,
                )
            });
        if escape {
            state.exit_trace();
            state.show_options = false;
            state.flyout = None;
            state.color_picker = None;
        }
        let dx = (right as i32) - (left as i32);
        let dy = (down as i32) - (up as i32);
        if (dx != 0 || dy != 0) && (state.tracing || state.trace.is_some()) {
            state.move_trace_2d(dx, dy, fine);
        }
        if zoom_in {
            state.zoom_button(graph, true);
        }
        if zoom_out {
            state.zoom_button(graph, false);
        }
        if reset {
            state.reset_view();
        }
    }
    if let Some(trace) = state.trace_result(graph) {
        let label = trace.label();
        child.ctx().accesskit_node_builder(response.id, |node| {
            node.set_label(label);
            node.set_live(egui::accesskit::Live::Polite);
        });
    }
    let painter = child.painter_at(plot);
    render::paint_plot(&painter, plot, graph, state, error_color, theme);
    let mut ctx = Ctx {
        graph,
        state,
        theme,
    };
    overlays::plot_controls(&mut child, plot, &mut ctx);
}

pub(super) fn copy_graph_bitmap(
    ctx: &egui::Context,
    graph: &Graphing,
    state: &GraphingUi,
    rect: egui::Rect,
    theme: &Theme,
) {
    render::copy_plot_bitmap(ctx, rect.size(), graph, state, theme);
}
