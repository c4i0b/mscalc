use eframe::egui;

use crate::calc::Graphing;
use crate::calc::graphing::{
    PlotAlign, PlotBounds, PlotOp, PlotOptions, PlotPalette, PlotScene, Rgb, TraceResult,
    equation_rgb, y_to_fraction,
};
use crate::i18n::{Language, graphing_error_message_label, graphing_text};

use super::super::super::theme::{Theme, ThemeMode};
use super::GraphingUi;
use crate::ui::view::active_language;

pub(super) fn curve_color(index: usize, theme: &Theme) -> egui::Color32 {
    let (r, g, b) = equation_rgb(index, theme.mode == ThemeMode::Dark);
    egui::Color32::from_rgb(r, g, b)
}

fn to_rgb(color: egui::Color32) -> Rgb {
    let [r, g, b, _] = color.to_array();
    Rgb(r, g, b)
}

pub(super) fn egui_color(color: Rgb) -> egui::Color32 {
    egui::Color32::from_rgb(color.0, color.1, color.2)
}

pub(super) fn paint_plot(
    painter: &egui::Painter,
    rect: egui::Rect,
    graph: &Graphing,
    state: &GraphingUi,
    error_color: egui::Color32,
    theme: &Theme,
) {
    let dark = graph
        .settings()
        .plot_theme
        .is_dark(theme.mode == ThemeMode::Dark);
    let plot_theme = Theme::new(if dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    });
    let palette = PlotPalette {
        background: to_rgb(plot_theme.display_background),
        border: to_rgb(plot_theme.border),
        axis: to_rgb(plot_theme.expression_text),
        label: to_rgb(plot_theme.disabled_text),
        text: to_rgb(plot_theme.display_text),
        accent: to_rgb(plot_theme.accent),
    };
    let bounds = PlotBounds {
        width: rect.width(),
        height: rect.height(),
    };
    let trace = state.trace_result(graph);
    let y_bounds = state.resolved_y_bounds(graph);
    let options = PlotOptions {
        y_range: state.viewport.y_range(),
        show_grid: graph.settings().show_grid,
        line_thickness: graph.line_thickness(),
    };
    let viewport = state.viewport;
    let active = state.active_row();
    let ops = state.cache_mut(|cache| {
        cache.build_scene(PlotScene {
            bounds,
            graph,
            viewport,
            active,
            trace: trace.as_ref(),
            palette: &palette,
            dark,
            options,
        })
    });
    painter.rect_filled(
        rect,
        egui::CornerRadius::ZERO,
        plot_theme.display_background,
    );
    paint_scene(painter, rect, &ops);
    if let Some(trace) = &trace {
        let font = egui::FontId::monospace(12.0);
        let label = trace.label();
        let anchor = trace_anchor(rect, state, trace, y_bounds);
        paint_overlay(
            painter,
            rect,
            &label,
            font,
            plot_theme.display_text,
            &plot_theme,
            anchor,
        );
    }
    let language = active_language(painter.ctx());
    let expression = state
        .error
        .as_ref()
        .map(|error| graphing_error_message_label(language, "Invalid expression", error));
    let message = expression
        .or_else(|| {
            state
                .range_error
                .as_ref()
                .map(|error| graphing_error_message_label(language, "Invalid range", error))
        })
        .or_else(|| {
            state
                .y_range_error
                .as_ref()
                .map(|error| graphing_error_message_label(language, "Invalid y range", error))
        });
    if let Some(message) = message {
        let font = egui::FontId::proportional(11.0);
        let color = if dark {
            egui::Color32::from_rgb(255, 110, 110)
        } else {
            error_color
        };
        paint_overlay(painter, rect, &message, font, color, &plot_theme, None);
    }
}

fn trace_anchor(
    rect: egui::Rect,
    state: &GraphingUi,
    trace: &TraceResult,
    y_bounds: Option<(f64, f64)>,
) -> Option<egui::Pos2> {
    match trace {
        TraceResult::Point { x, y, .. } => {
            let xf = state.viewport.x_to_fraction(*x).clamp(0.0, 1.0);
            let yf = y_bounds
                .map(|(low, high)| y_to_fraction(*y, low, high).clamp(0.0, 1.0))
                .unwrap_or(0.5);
            Some(egui::pos2(
                rect.left() + rect.width() * xf as f32,
                rect.top() + rect.height() * yf as f32,
            ))
        }
        TraceResult::Undefined { x, .. } => {
            let xf = state.viewport.x_to_fraction(*x).clamp(0.0, 1.0) as f32;
            Some(egui::pos2(rect.left() + rect.width() * xf, rect.center().y))
        }
    }
}

fn paint_scene(painter: &egui::Painter, rect: egui::Rect, ops: &[PlotOp]) {
    let point = |x: f32, y: f32| egui::pos2(rect.left() + x, rect.top() + y);
    for op in ops {
        match op {
            PlotOp::Line {
                from,
                to,
                color,
                width,
            } => {
                let stroke = egui::Stroke::new(*width, egui_color(*color));
                painter.line_segment([point(from.0, from.1), point(to.0, to.1)], stroke);
            }
            PlotOp::Rect {
                min,
                max,
                fill,
                stroke,
            } => {
                let area = egui::Rect::from_min_max(point(min.0, min.1), point(max.0, max.1));
                if let Some(color) = fill {
                    painter.rect_filled(area, egui::CornerRadius::ZERO, egui_color(*color));
                }
                if let Some((color, width)) = stroke {
                    let stroke = egui::Stroke::new(*width, egui_color(*color));
                    painter.rect_stroke(
                        area,
                        egui::CornerRadius::ZERO,
                        stroke,
                        egui::StrokeKind::Inside,
                    );
                }
            }
            PlotOp::Circle {
                center,
                radius,
                fill,
                stroke,
            } => {
                let center = point(center.0, center.1);
                if let Some(color) = fill {
                    painter.circle_filled(center, *radius, egui_color(*color));
                }
                if let Some((color, width)) = stroke {
                    let stroke = egui::Stroke::new(*width, egui_color(*color));
                    painter.circle_stroke(center, *radius, stroke);
                }
            }
            PlotOp::Text {
                pos,
                align,
                text,
                size,
                mono,
                color,
            } => {
                let font = if *mono {
                    egui::FontId::monospace(*size)
                } else {
                    egui::FontId::proportional(*size)
                };
                let align = match align {
                    PlotAlign::LeftBottom => egui::Align2::LEFT_BOTTOM,
                    PlotAlign::RightBottom => egui::Align2::RIGHT_BOTTOM,
                    PlotAlign::CenterBottom => egui::Align2::CENTER_BOTTOM,
                    PlotAlign::LeftCenter => egui::Align2::LEFT_CENTER,
                    PlotAlign::LeftTop => egui::Align2::LEFT_TOP,
                    PlotAlign::CenterCenter => egui::Align2::CENTER_CENTER,
                };
                painter.text(point(pos.0, pos.1), align, text, font, egui_color(*color));
            }
        }
    }
}

fn paint_overlay(
    painter: &egui::Painter,
    rect: egui::Rect,
    text: &str,
    font: egui::FontId,
    color: egui::Color32,
    theme: &Theme,
    anchor: Option<egui::Pos2>,
) {
    let point_border = anchor.is_some();
    let width = (rect.width() - 16.0).max(1.0);
    let galley = painter.layout(text.to_string(), font, color, width);
    let box_size = galley.size() + egui::vec2(8.0, 4.0);
    let origin = match anchor {
        Some(point) => {
            let x = (point.x + 10.0)
                .min(rect.right() - box_size.x - 4.0)
                .max(rect.left() + 4.0);
            let above = (point.y - box_size.y - 10.0).max(rect.top() + 4.0);
            let y = above.min((rect.bottom() - box_size.y - 4.0).max(rect.top() + 4.0));
            egui::pos2(x, y)
        }
        None => egui::pos2(rect.left() + 8.0, rect.bottom() - 12.0 - galley.size().y),
    };
    let background = egui::Rect::from_min_size(origin, box_size);
    painter.rect_filled(background, egui::CornerRadius::same(4), theme.background);
    let border = if point_border { theme.border } else { color };
    let stroke = egui::Stroke::new(1.0, border);
    painter.rect_stroke(
        background,
        egui::CornerRadius::same(4),
        stroke,
        egui::StrokeKind::Inside,
    );
    painter.galley(origin + egui::vec2(4.0, 2.0), galley, color);
}

pub(super) fn copy_plot_bitmap(
    ctx: &egui::Context,
    size: egui::Vec2,
    graph: &Graphing,
    state: &GraphingUi,
    theme: &Theme,
) {
    let dark = graph
        .settings()
        .plot_theme
        .is_dark(theme.mode == ThemeMode::Dark);
    let plot_theme = Theme::new(if dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    });
    let palette = PlotPalette {
        background: to_rgb(plot_theme.display_background),
        border: to_rgb(plot_theme.border),
        axis: to_rgb(plot_theme.expression_text),
        label: to_rgb(plot_theme.disabled_text),
        text: to_rgb(plot_theme.display_text),
        accent: to_rgb(plot_theme.accent),
    };
    let bounds = PlotBounds {
        width: size.x,
        height: size.y,
    };
    let trace = state.trace_result(graph);
    let options = PlotOptions {
        y_range: state.viewport.y_range(),
        show_grid: graph.settings().show_grid,
        line_thickness: graph.line_thickness(),
    };
    let viewport = state.viewport;
    let active = state.active_row();
    let ops = state.cache_mut(|cache| {
        cache.build_scene(PlotScene {
            bounds,
            graph,
            viewport,
            active,
            trace: trace.as_ref(),
            palette: &palette,
            dark,
            options,
        })
    });
    let image = crate::calc::graphing::rasterize_scene(&ops, bounds, palette.background);
    if !image.is_empty() {
        let color_image = egui::ColorImage::from_rgba_unmultiplied(
            [image.width(), image.height()],
            image.pixels(),
        );
        ctx.copy_image(color_image);
    }
}

pub(super) fn export_plot_bitmap(
    graph: &Graphing,
    state: &mut GraphingUi,
    size: egui::Vec2,
    theme: &Theme,
    language: Language,
) {
    let dark = graph
        .settings()
        .plot_theme
        .is_dark(theme.mode == ThemeMode::Dark);
    let plot_theme = Theme::new(if dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    });
    let palette = PlotPalette {
        background: to_rgb(plot_theme.display_background),
        border: to_rgb(plot_theme.border),
        axis: to_rgb(plot_theme.expression_text),
        label: to_rgb(plot_theme.disabled_text),
        text: to_rgb(plot_theme.display_text),
        accent: to_rgb(plot_theme.accent),
    };
    let bounds = PlotBounds {
        width: size.x,
        height: size.y,
    };
    let trace = state.trace_result(graph);
    let options = PlotOptions {
        y_range: state.viewport.y_range(),
        show_grid: graph.settings().show_grid,
        line_thickness: graph.line_thickness(),
    };
    let viewport = state.viewport;
    let active = state.active_row();
    let ops = state.cache_mut(|cache| {
        cache.build_scene(PlotScene {
            bounds,
            graph,
            viewport,
            active,
            trace: trace.as_ref(),
            palette: &palette,
            dark,
            options,
        })
    });
    let image = crate::calc::graphing::rasterize_scene(&ops, bounds, palette.background);
    let path = state.export_path.trim().to_string();
    let failed = graphing_text(language, "Export failed");
    let exported = graphing_text(language, "Exported");
    let status = if path.is_empty() {
        failed.to_string()
    } else {
        match image.export_png(&path) {
            Ok(()) => format!("{exported}: {path}"),
            Err(error) => format!("{failed}: {error}"),
        }
    };
    state.export_status = Some(status);
}

pub(super) use super::buttons::{
    icon_button, menu_item, menu_trigger_button, paint_copy_icon, paint_gear_icon,
    paint_reset_icon, paint_share_icon, paint_table_icon, paint_trace_icon, paint_zoom_icon,
};
