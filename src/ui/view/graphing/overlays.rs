use eframe::egui;

use crate::calc::AngleUnit;
use crate::calc::graphing::{LineThickness, PlotTheme};
use crate::i18n::graphing_text;
use crate::ui::fonts;
use crate::ui::theme::Theme;
use crate::ui::view::widgets::{paint_focus_ring, selector_button};
use crate::ui::view::{BUTTON_CORNER_RADIUS, active_language};

use super::Ctx;
use super::export_ui;
use super::render::{
    paint_copy_icon, paint_gear_icon, paint_reset_icon, paint_share_icon, paint_table_icon,
    paint_trace_icon, paint_zoom_icon,
};

const BUTTON: f32 = 28.0;
const GAP: f32 = 4.0;
const MARGIN: f32 = 6.0;
const PANEL_WIDTH: f32 = 272.0;

enum Chip<'a> {
    Text(&'a str),
    Reset,
    Share,
    Gear,
    Trace,
    Copy,
    Table,
    ZoomIn,
    ZoomOut,
}

pub(super) fn plot_controls(
    ui: &mut egui::Ui,
    plot: egui::Rect,
    ctx: &mut Ctx,
) -> Option<egui::Rect> {
    if plot.width() <= 1.0 || plot.height() <= 1.0 {
        return None;
    }
    let language = active_language(ui.ctx());
    let theme = ctx.theme;
    let trace_label = graphing_text(
        language,
        if ctx.state.tracing {
            "Stop tracing"
        } else {
            "Trace"
        },
    );
    let settings_label = graphing_text(language, "Graph options");
    let table_label = graphing_text(language, "Table");
    let analysis_label = graphing_text(language, "Analysis");
    let copy_label = graphing_text(language, "Copy graph");
    let save_label = graphing_text(language, "Save PNG…");

    // Top-left: table and analysis toggles.
    let mut x = plot.left() + MARGIN;
    let y = plot.top() + MARGIN;
    let table_rect = egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(BUTTON, BUTTON));
    if chip(
        ui,
        table_rect,
        "graph-overlay-table",
        Chip::Table,
        table_label,
        ctx.state.show_table,
        theme,
    ) {
        ctx.state.show_table = !ctx.state.show_table;
    }
    x += BUTTON + GAP;
    let analysis_rect = egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(BUTTON, BUTTON));
    if chip(
        ui,
        analysis_rect,
        "graph-overlay-analysis",
        Chip::Text("fx"),
        analysis_label,
        ctx.state.show_analysis,
        theme,
    ) {
        ctx.state.show_analysis = !ctx.state.show_analysis;
    }

    // Top-right: copy, trace, share/save and options flyout trigger.
    let top_right = plot.right() - MARGIN;
    let settings_rect = egui::Rect::from_min_size(
        egui::pos2(top_right - BUTTON, y),
        egui::vec2(BUTTON, BUTTON),
    );
    if chip(
        ui,
        settings_rect,
        "graph-overlay-options",
        Chip::Gear,
        settings_label,
        ctx.state.show_options,
        theme,
    ) {
        ctx.state.show_options = !ctx.state.show_options;
        ctx.state.color_picker = None;
        ctx.state.flyout = None;
    }
    let share_rect = egui::Rect::from_min_size(
        egui::pos2(settings_rect.left() - GAP - BUTTON, y),
        egui::vec2(BUTTON, BUTTON),
    );
    if chip(
        ui,
        share_rect,
        "graph-overlay-save",
        Chip::Share,
        save_label,
        false,
        theme,
    ) {
        export_ui::open_save_dialog(ctx.state, ui.ctx(), language);
    }
    let trace_rect = egui::Rect::from_min_size(
        egui::pos2(share_rect.left() - GAP - BUTTON, y),
        egui::vec2(BUTTON, BUTTON),
    );
    if chip(
        ui,
        trace_rect,
        "graph-overlay-trace",
        Chip::Trace,
        trace_label,
        ctx.state.tracing,
        theme,
    ) {
        ctx.state.toggle_trace();
    }
    let copy_rect = egui::Rect::from_min_size(
        egui::pos2(trace_rect.left() - GAP - BUTTON, y),
        egui::vec2(BUTTON, BUTTON),
    );
    if chip(
        ui,
        copy_rect,
        "graph-overlay-copy",
        Chip::Copy,
        copy_label,
        false,
        theme,
    ) {
        super::plot_view::copy_graph_bitmap(ui.ctx(), ctx.graph, ctx.state, plot, theme);
    }

    // Bottom-right: repeatable zoom in/out and reset both ranges.
    let bottom = plot.bottom() - MARGIN;
    let reset_rect = egui::Rect::from_min_size(
        egui::pos2(top_right - BUTTON, bottom - BUTTON),
        egui::vec2(BUTTON, BUTTON),
    );
    if chip(
        ui,
        reset_rect,
        "graph-overlay-reset",
        Chip::Reset,
        graphing_text(language, "Reset view"),
        false,
        theme,
    ) {
        ctx.state.reset_view();
    }
    let zoom_out_rect = egui::Rect::from_min_size(
        egui::pos2(top_right - BUTTON, reset_rect.top() - GAP - BUTTON),
        egui::vec2(BUTTON, BUTTON),
    );
    if chip(
        ui,
        zoom_out_rect,
        "graph-overlay-zoom-out",
        Chip::ZoomOut,
        graphing_text(language, "Zoom out"),
        false,
        theme,
    ) {
        ctx.state.zoom_button(ctx.graph, false);
    }
    let zoom_in_rect = egui::Rect::from_min_size(
        egui::pos2(top_right - BUTTON, zoom_out_rect.top() - GAP - BUTTON),
        egui::vec2(BUTTON, BUTTON),
    );
    if chip(
        ui,
        zoom_in_rect,
        "graph-overlay-zoom-in",
        Chip::ZoomIn,
        graphing_text(language, "Zoom in"),
        false,
        theme,
    ) {
        ctx.state.zoom_button(ctx.graph, true);
    }

    if ctx.state.show_options {
        let dismissed = settings_flyout(ui, settings_rect, ctx);
        if dismissed {
            ctx.state.show_options = false;
        }
    }
    Some(settings_rect)
}

fn chip(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    id: &str,
    content: Chip<'_>,
    accessible: &str,
    active: bool,
    theme: &Theme,
) -> bool {
    let response = ui.interact(
        rect,
        ui.scope_id().with(("graph-overlay", id)),
        egui::Sense::click(),
    );
    let hovered = response.hovered() || response.is_pointer_button_down_on();
    let fill = if active || hovered {
        theme.function_key_hover
    } else {
        theme.function_key_background
    };
    let border = if active { theme.accent } else { theme.border };
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(BUTTON_CORNER_RADIUS),
        fill,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    match content {
        Chip::Text(glyph) => {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                glyph,
                fonts::semibold(12.0),
                theme.function_key_text,
            );
        }
        Chip::Reset => paint_reset_icon(painter, rect.center(), theme.function_key_text),
        Chip::Share => paint_share_icon(painter, rect.center(), theme.function_key_text),
        Chip::Gear => paint_gear_icon(painter, rect.center(), theme.function_key_text),
        Chip::Trace => paint_trace_icon(painter, rect.center(), theme.function_key_text),
        Chip::Copy => paint_copy_icon(painter, rect.center(), theme.function_key_text, fill),
        Chip::Table => paint_table_icon(painter, rect.center(), theme.function_key_text),
        Chip::ZoomIn => paint_zoom_icon(painter, rect.center(), theme.function_key_text, true),
        Chip::ZoomOut => paint_zoom_icon(painter, rect.center(), theme.function_key_text, false),
    }
    paint_focus_ring(painter, &response, rect, theme);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), active, accessible)
    });
    let response = response.on_hover_text(accessible);
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

fn settings_flyout(ui: &egui::Ui, anchor: egui::Rect, ctx: &mut Ctx) -> bool {
    let theme = ctx.theme;
    let screen = ui.ctx().input(|input| input.content_rect());
    let x = anchor
        .right()
        .min(screen.right() - PANEL_WIDTH - 4.0)
        .max(screen.left() + 4.0);
    let y = anchor.bottom() + 4.0;
    let mut apply_x = false;
    let mut apply_y = false;
    let mut reset_view = false;
    let mut close = false;
    let mut set_angle = None;
    let mut set_thickness = None;
    let mut set_theme = None;
    let mut toggle_grid = false;

    let area = egui::Area::new(egui::Id::unique("graph-options-flyout"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(x, y))
        .show(ui.ctx(), |ui| {
            egui::Frame::new()
                .fill(theme.background)
                .stroke(egui::Stroke::new(1.0, theme.border))
                .corner_radius(egui::CornerRadius::same(6))
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    ui.set_width(PANEL_WIDTH - 16.0);
                    ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                    ui.horizontal(|ui| {
                        ui.strong("Graph options");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let close_text = active_language(ui.ctx()).strings().close;
                            if ui.small_button("×").on_hover_text(close_text).clicked() {
                                close = true;
                            }
                        });
                    });
                    ui.label(egui::RichText::new("Range").size(11.0).strong());
                    egui::Grid::new("graph-options-range")
                        .num_columns(2)
                        .spacing(egui::vec2(4.0, 2.0))
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new("x-min").size(11.0));
                            if ui
                                .add(
                                    egui::TextEdit::singleline(&mut ctx.state.x_min_text)
                                        .desired_width(68.0),
                                )
                                .changed()
                            {
                                apply_x = true;
                            }
                            ui.label(egui::RichText::new("x-max").size(11.0));
                            if ui
                                .add(
                                    egui::TextEdit::singleline(&mut ctx.state.x_max_text)
                                        .desired_width(68.0),
                                )
                                .changed()
                            {
                                apply_x = true;
                            }
                            ui.end_row();
                            ui.label(egui::RichText::new("y-min").size(11.0));
                            let (y_min_hint, y_max_hint) = ctx.state.y_placeholders(ctx.graph);
                            if ui
                                .add(
                                    egui::TextEdit::singleline(&mut ctx.state.y_min_text)
                                        .desired_width(68.0)
                                        .hint_text(y_min_hint),
                                )
                                .changed()
                            {
                                apply_y = true;
                            }
                            ui.label(egui::RichText::new("y-max").size(11.0));
                            if ui
                                .add(
                                    egui::TextEdit::singleline(&mut ctx.state.y_max_text)
                                        .desired_width(68.0)
                                        .hint_text(y_max_hint),
                                )
                                .changed()
                            {
                                apply_y = true;
                            }
                            ui.end_row();
                        });
                    if let Some(error) = &ctx.state.range_error {
                        ui.label(
                            egui::RichText::new(error)
                                .size(10.0)
                                .color(ui.visuals().error_fg_color),
                        );
                    }
                    if let Some(error) = &ctx.state.y_range_error {
                        ui.label(
                            egui::RichText::new(error)
                                .size(10.0)
                                .color(ui.visuals().error_fg_color),
                        );
                    }
                    let reset_label =
                        crate::i18n::graphing_text(active_language(ui.ctx()), "Reset view");
                    if selector_button(
                        ui,
                        reset_label,
                        false,
                        theme,
                        egui::vec2(PANEL_WIDTH - 16.0, 24.0),
                    ) {
                        reset_view = true;
                    }
                    ui.label(egui::RichText::new("Units").size(11.0).strong());
                    ui.horizontal(|ui| {
                        let width = (PANEL_WIDTH - 16.0 - 8.0) / 3.0;
                        for (unit, label) in [
                            (AngleUnit::Radians, "Radians"),
                            (AngleUnit::Degrees, "Degrees"),
                            (AngleUnit::Gradians, "Gradians"),
                        ] {
                            if selector_button(
                                ui,
                                label,
                                ctx.graph.angle_unit() == unit,
                                theme,
                                egui::vec2(width, 22.0),
                            ) {
                                set_angle = Some(unit);
                            }
                        }
                    });
                    ui.label(egui::RichText::new("Line thickness").size(11.0).strong());
                    ui.horizontal(|ui| {
                        let width = (PANEL_WIDTH - 16.0 - 8.0) / 3.0;
                        for thickness in LineThickness::ALL {
                            if selector_button(
                                ui,
                                thickness.label(),
                                ctx.graph.line_thickness() == thickness,
                                theme,
                                egui::vec2(width, 22.0),
                            ) {
                                set_thickness = Some(thickness);
                            }
                        }
                    });
                    ui.label(egui::RichText::new("Graph theme").size(11.0).strong());
                    for chunk in PlotTheme::ALL.chunks(3) {
                        ui.horizontal(|ui| {
                            let width = (PANEL_WIDTH - 16.0 - 8.0) / 3.0;
                            for plot_theme in chunk {
                                if selector_button(
                                    ui,
                                    plot_theme.label(),
                                    ctx.graph.plot_theme() == *plot_theme,
                                    theme,
                                    egui::vec2(width, 22.0),
                                ) {
                                    set_theme = Some(*plot_theme);
                                }
                            }
                        });
                    }
                    let grid_label = crate::i18n::graphing_text(active_language(ui.ctx()), "Grid");
                    if selector_button(
                        ui,
                        grid_label,
                        ctx.graph.show_grid(),
                        theme,
                        egui::vec2(PANEL_WIDTH - 16.0, 24.0),
                    ) {
                        toggle_grid = true;
                    }
                });
        });
    if apply_x {
        ctx.state.apply_range();
    }
    if apply_y {
        ctx.state.apply_y_range();
    }
    if reset_view {
        ctx.state.reset_view();
    }
    if let Some(unit) = set_angle {
        ctx.state.set_angle_unit(ctx.graph, unit);
    }
    if let Some(thickness) = set_thickness {
        ctx.graph.set_line_thickness(thickness);
    }
    if let Some(plot_theme) = set_theme {
        ctx.graph.set_plot_theme(plot_theme);
    }
    if toggle_grid {
        ctx.graph.toggle_grid();
    }
    let pointer = ui.input(|input| input.pointer.interact_pos());
    let clicked = ui.input(|input| input.pointer.any_click());
    let outside = clicked
        && pointer.is_some_and(|pos| !area.response.rect.contains(pos) && !anchor.contains(pos));
    close || outside || ui.input(|input| input.key_pressed(egui::Key::Escape))
}
