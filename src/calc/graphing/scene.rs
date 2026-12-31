#[path = "scene_grid.rs"]
mod scene_grid;

use super::Graphing;
use super::implicit::implicit_segments;
use super::plot::{
    PLOT_SAMPLES, auto_y_range_from_samples, clip_segment, equation_rgb, normalize_point,
    y_to_fraction,
};
use super::settings::LineThickness;
use super::shading::{SHADE_SAMPLES, ShadeBand, blend_shade, shade_bands};
use super::trace::TraceResult;
use super::viewport::Viewport;
use super::yrange::YRange;
use scene_grid::push_grid;

const SHADE_STRENGTH: f32 = 0.22;
const CURVE_WIDTH: f32 = 1.8;
const ACTIVE_CURVE_WIDTH: f32 = 2.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlotAlign {
    LeftBottom,
    RightBottom,
    CenterBottom,
    LeftCenter,
    LeftTop,
    CenterCenter,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PlotOp {
    Line {
        from: (f32, f32),
        to: (f32, f32),
        color: Rgb,
        width: f32,
    },
    Rect {
        min: (f32, f32),
        max: (f32, f32),
        fill: Option<Rgb>,
        stroke: Option<(Rgb, f32)>,
    },
    Circle {
        center: (f32, f32),
        radius: f32,
        fill: Option<Rgb>,
        stroke: Option<(Rgb, f32)>,
    },
    Text {
        pos: (f32, f32),
        align: PlotAlign,
        text: String,
        size: f32,
        mono: bool,
        color: Rgb,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlotPalette {
    pub background: Rgb,
    pub border: Rgb,
    pub axis: Rgb,
    pub label: Rgb,
    pub text: Rgb,
    pub accent: Rgb,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlotBounds {
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlotOptions {
    pub y_range: YRange,
    pub show_grid: bool,
    pub line_thickness: LineThickness,
}

impl Default for PlotOptions {
    fn default() -> Self {
        Self {
            y_range: YRange::Auto,
            show_grid: true,
            line_thickness: LineThickness::Medium,
        }
    }
}

pub struct PlotScene<'a> {
    pub bounds: PlotBounds,
    pub graph: &'a Graphing,
    pub viewport: Viewport,
    pub active: usize,
    pub trace: Option<&'a TraceResult>,
    pub palette: &'a PlotPalette,
    pub dark: bool,
    pub options: PlotOptions,
}

/// Builds every draw operation for the plot in local coordinates relative to the plot
/// rectangle with the default automatic range and grid.
pub fn plot_scene(
    bounds: PlotBounds,
    graph: &Graphing,
    viewport: Viewport,
    active: usize,
    trace: Option<&TraceResult>,
    palette: &PlotPalette,
    dark: bool,
) -> Vec<PlotOp> {
    build_plot_scene(PlotScene {
        bounds,
        graph,
        viewport,
        active,
        trace,
        palette,
        dark,
        options: PlotOptions {
            y_range: viewport.y_range(),
            ..PlotOptions::default()
        },
    })
}

/// Builds every draw operation for the plot in local coordinates relative to the plot
/// rectangle. Keeps plotting geometry pure and independent from the UI toolkit.
pub fn build_plot_scene(scene: PlotScene<'_>) -> Vec<PlotOp> {
    let graph = scene.graph;
    let viewport = scene.viewport;
    let samples = graph.sample_all(viewport.x_min(), viewport.x_max(), PLOT_SAMPLES);
    let auto_y = auto_y_range_from_samples(graph, viewport, &samples);
    build_plot_scene_parts(scene, &samples, auto_y)
}

/// builds a plot scene from precomputed samples and automatic y bounds.
pub(super) fn build_plot_scene_parts(
    scene: PlotScene<'_>,
    samples: &[Vec<Option<(f64, f64)>>],
    auto_y: Option<(f64, f64)>,
) -> Vec<PlotOp> {
    let PlotScene {
        bounds,
        graph,
        viewport,
        active,
        trace,
        palette,
        dark,
        options,
    } = scene;
    let mut ops = Vec::new();
    if bounds.width <= 1.0 || bounds.height <= 1.0 {
        return ops;
    }
    let y_range = options.y_range.resolve(auto_y);
    let thickness = options.line_thickness.factor();
    let comparison_bands: Vec<Vec<ShadeBand>> = (0..samples.len())
        .map(|index| {
            if graph.is_equation_visible(index)
                && !graph.is_implicit(index)
                && graph.is_comparison(index)
            {
                shade_bands(graph, index, viewport, SHADE_SAMPLES)
            } else {
                Vec::new()
            }
        })
        .collect();
    if y_range.is_some() {
        for (index, bands) in comparison_bands.iter().enumerate() {
            if bands.is_empty() {
                continue;
            }
            let color_index = graph.equation_color(index).unwrap_or(index);
            let (r, g, b) = equation_rgb(color_index, dark);
            let color = Rgb(r, g, b);
            let fill = blend_shade(color, palette.background, SHADE_STRENGTH);
            push_shading(&mut ops, bounds, bands, fill);
        }
    }
    push_grid(
        &mut ops,
        bounds,
        viewport,
        y_range,
        palette,
        options.show_grid,
    );
    if let Some((y_min, y_max)) = y_range {
        for (index, points) in samples.iter().enumerate() {
            if !graph.is_equation_visible(index)
                || graph.is_implicit(index)
                || graph.is_empty_equation(index)
            {
                continue;
            }
            let color_index = graph.equation_color(index).unwrap_or(index);
            let (r, g, b) = equation_rgb(color_index, dark);
            let color = Rgb(r, g, b);
            let base = if index == active {
                ACTIVE_CURVE_WIDTH
            } else {
                CURVE_WIDTH
            };
            let width = base * thickness;
            if graph.is_comparison(index) {
                push_comparison_boundaries(
                    &mut ops,
                    bounds,
                    &comparison_bands[index],
                    color,
                    width,
                );
            } else {
                push_curve(
                    &mut ops, bounds, viewport, points, y_min, y_max, color, width,
                );
            }
        }
        for index in 0..samples.len() {
            if !graph.is_equation_visible(index) || !graph.is_implicit(index) {
                continue;
            }
            let color_index = graph.equation_color(index).unwrap_or(index);
            let (r, g, b) = equation_rgb(color_index, dark);
            let color = Rgb(r, g, b);
            let base = if index == active {
                ACTIVE_CURVE_WIDTH
            } else {
                CURVE_WIDTH
            };
            for (from, to) in implicit_segments(graph, index, viewport, y_min, y_max) {
                push_line(
                    &mut ops,
                    (bounds.width * from.0, bounds.height * from.1),
                    (bounds.width * to.0, bounds.height * to.1),
                    color,
                    base * thickness,
                );
            }
        }
    } else {
        ops.push(PlotOp::Text {
            pos: (bounds.width * 0.5, bounds.height * 0.5),
            align: PlotAlign::CenterCenter,
            text: "No real values in the current view".to_string(),
            size: 14.0,
            mono: false,
            color: palette.label,
        });
    }
    if let Some(trace) = trace {
        push_trace(&mut ops, bounds, viewport, y_range, trace, palette);
    }
    let border = egui_free_rect(bounds, None, Some((palette.border, 1.0)));
    ops.push(border);
    ops
}

fn push_shading(ops: &mut Vec<PlotOp>, bounds: PlotBounds, bands: &[ShadeBand], fill: Rgb) {
    for band in bands {
        let min = ((band.start as f32) * bounds.width, 0.0);
        let max = ((band.end as f32) * bounds.width, bounds.height);
        ops.push(PlotOp::Rect {
            min,
            max,
            fill: Some(fill),
            stroke: None,
        });
    }
}

fn push_comparison_boundaries(
    ops: &mut Vec<PlotOp>,
    bounds: PlotBounds,
    bands: &[ShadeBand],
    color: Rgb,
    width: f32,
) {
    for band in bands {
        if band.start > 0.0 {
            let x = (band.start as f32) * bounds.width;
            push_line(ops, (x, 0.0), (x, bounds.height), color, width);
        }
        if band.end < 1.0 {
            let x = (band.end as f32) * bounds.width;
            push_line(ops, (x, 0.0), (x, bounds.height), color, width);
        }
    }
}

fn egui_free_rect(bounds: PlotBounds, fill: Option<Rgb>, stroke: Option<(Rgb, f32)>) -> PlotOp {
    PlotOp::Rect {
        min: (0.0, 0.0),
        max: (bounds.width, bounds.height),
        fill,
        stroke,
    }
}

pub(super) fn push_line(
    ops: &mut Vec<PlotOp>,
    from: (f32, f32),
    to: (f32, f32),
    color: Rgb,
    width: f32,
) {
    ops.push(PlotOp::Line {
        from,
        to,
        color,
        width,
    });
}

#[allow(clippy::too_many_arguments)]
fn push_curve(
    ops: &mut Vec<PlotOp>,
    bounds: PlotBounds,
    viewport: Viewport,
    points: &[Option<(f64, f64)>],
    y_min: f64,
    y_max: f64,
    color: Rgb,
    width: f32,
) {
    let mut previous = None;
    for point in points {
        let current = normalize_point(viewport, *point, y_min, y_max);
        if let (Some(start), Some(end)) = (previous, current)
            && let Some((start, end)) = clip_segment(start, end)
        {
            push_line(
                ops,
                (
                    bounds.width * start.0 as f32,
                    bounds.height * start.1 as f32,
                ),
                (bounds.width * end.0 as f32, bounds.height * end.1 as f32),
                color,
                width,
            );
        }
        previous = current;
    }
}

fn push_trace(
    ops: &mut Vec<PlotOp>,
    bounds: PlotBounds,
    viewport: Viewport,
    y_range: Option<(f64, f64)>,
    trace: &TraceResult,
    palette: &PlotPalette,
) {
    let xf = viewport.x_to_fraction(trace.x()).clamp(0.0, 1.0) as f32;
    let gx = bounds.width * xf;
    push_line(ops, (gx, 0.0), (gx, bounds.height), palette.label, 1.0);
    if let (TraceResult::Point { y, .. }, Some((y_min, y_max))) = (trace, y_range) {
        let yf = y_to_fraction(*y, y_min, y_max);
        if yf.is_finite() && (0.0..=1.0).contains(&yf) {
            let center = (gx, bounds.height * yf as f32);
            ops.push(PlotOp::Circle {
                center,
                radius: 4.0,
                fill: Some(palette.accent),
                stroke: Some((palette.background, 1.0)),
            });
        }
    }
}

#[cfg(test)]
#[path = "scene_tests.rs"]
mod tests;
