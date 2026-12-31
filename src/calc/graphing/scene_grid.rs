use super::super::plot::y_to_fraction;
use super::super::viewport::{Viewport, axis_ticks, format_tick, nice_step};
use super::{PlotAlign, PlotBounds, PlotOp, PlotPalette, push_line};

const GRID_TARGET_X: usize = 6;
const GRID_TARGET_Y: usize = 4;
const AXIS_WIDTH: f32 = 1.5;

pub(super) fn push_grid(
    ops: &mut Vec<PlotOp>,
    bounds: PlotBounds,
    viewport: Viewport,
    y_range: Option<(f64, f64)>,
    palette: &PlotPalette,
    show_grid: bool,
) {
    let x_step = nice_step(viewport.span(), GRID_TARGET_X);
    let x_ticks = axis_ticks(viewport.x_min(), viewport.x_max(), GRID_TARGET_X);
    for x in x_ticks {
        let sx = bounds.width * viewport.x_to_fraction(x) as f32;
        if show_grid {
            push_line(ops, (sx, 0.0), (sx, bounds.height), palette.border, 1.0);
        }
        if x_step > 0.0 {
            let align = if sx < 24.0 {
                PlotAlign::LeftBottom
            } else if bounds.width - sx < 24.0 {
                PlotAlign::RightBottom
            } else {
                PlotAlign::CenterBottom
            };
            ops.push(PlotOp::Text {
                pos: (sx, bounds.height - 2.0),
                align,
                text: format_tick(x, x_step),
                size: 10.0,
                mono: false,
                color: palette.label,
            });
        }
    }
    if let Some((y_min, y_max)) = y_range {
        let y_step = nice_step(y_max - y_min, GRID_TARGET_Y);
        for y in axis_ticks(y_min, y_max, GRID_TARGET_Y) {
            let sy = bounds.height * y_to_fraction(y, y_min, y_max) as f32;
            if show_grid {
                push_line(ops, (0.0, sy), (bounds.width, sy), palette.border, 1.0);
            }
            if y_step > 0.0 {
                ops.push(PlotOp::Text {
                    pos: (4.0, sy),
                    align: PlotAlign::LeftCenter,
                    text: format_tick(y, y_step),
                    size: 10.0,
                    mono: false,
                    color: palette.label,
                });
            }
        }
        if y_min <= 0.0 && 0.0 <= y_max {
            let sy = bounds.height * y_to_fraction(0.0, y_min, y_max) as f32;
            push_line(ops, (0.0, sy), (bounds.width, sy), palette.axis, AXIS_WIDTH);
            ops.push(PlotOp::Text {
                pos: (bounds.width - 4.0, sy - 2.0),
                align: PlotAlign::RightBottom,
                text: "x".to_string(),
                size: 11.0,
                mono: false,
                color: palette.label,
            });
        } else {
            ops.push(PlotOp::Text {
                pos: (bounds.width - 4.0, bounds.height - 2.0),
                align: PlotAlign::RightBottom,
                text: "x".to_string(),
                size: 11.0,
                mono: false,
                color: palette.label,
            });
        }
    }
    if viewport.contains_x(0.0) {
        let sx = bounds.width * viewport.x_to_fraction(0.0) as f32;
        push_line(
            ops,
            (sx, 0.0),
            (sx, bounds.height),
            palette.axis,
            AXIS_WIDTH,
        );
        ops.push(PlotOp::Text {
            pos: (sx + 4.0, 10.0),
            align: PlotAlign::LeftCenter,
            text: "y".to_string(),
            size: 11.0,
            mono: false,
            color: palette.label,
        });
    } else {
        ops.push(PlotOp::Text {
            pos: (4.0, 10.0),
            align: PlotAlign::LeftCenter,
            text: "y".to_string(),
            size: 11.0,
            mono: false,
            color: palette.label,
        });
    }
}
