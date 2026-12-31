use super::implicit::{implicit_y_at_x, implicit_y_bounds, nearest_contour_point};
use super::viewport::Viewport;
use super::{GraphError, Graphing};

/// Fraction of the viewport width moved by one keyboard trace step.
pub const TRACE_STEP_FRACTION: f64 = 0.02;
/// Fine step used with Shift held.
pub const TRACE_FINE_STEP_FRACTION: f64 = 0.004;

/// Persistent two-dimensional trace cursor stored as viewport fractions. The
/// horizontal fraction always exists; the vertical fraction is optional until the
/// pointer or arrow keys position the cursor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TraceCursor {
    x_fraction: f64,
    y_fraction: Option<f64>,
}

impl TraceCursor {
    pub fn at_fraction(fraction: f64) -> Self {
        Self {
            x_fraction: clamp_fraction(fraction),
            y_fraction: None,
        }
    }

    pub fn at_point(x_fraction: f64, y_fraction: f64) -> Self {
        Self {
            x_fraction: clamp_fraction(x_fraction),
            y_fraction: Some(clamp_fraction(y_fraction)),
        }
    }

    pub fn fraction(&self) -> f64 {
        self.x_fraction
    }

    pub fn y_fraction(&self) -> Option<f64> {
        self.y_fraction
    }

    /// Move the horizontal cursor by `steps` keyboard increments, clamped to the plot.
    pub fn nudge(&mut self, steps: i32) {
        let delta = steps as f64 * TRACE_STEP_FRACTION;
        self.x_fraction = (self.x_fraction + delta).clamp(0.0, 1.0);
    }

    pub fn nudge_2d(&mut self, x_steps: i32, y_steps: i32, fine: bool) {
        let step = if fine {
            TRACE_FINE_STEP_FRACTION
        } else {
            TRACE_STEP_FRACTION
        };
        self.x_fraction = (self.x_fraction + x_steps as f64 * step).clamp(0.0, 1.0);
        let y = self.y_fraction.unwrap_or(0.5) + y_steps as f64 * step;
        self.y_fraction = Some(y.clamp(0.0, 1.0));
    }

    pub fn trace(&self, graph: &Graphing, viewport: &Viewport) -> TraceResult {
        trace_at(graph, viewport, self.x_fraction)
    }

    pub fn trace_nearest(
        &self,
        graph: &Graphing,
        viewport: &Viewport,
        y_bounds: Option<(f64, f64)>,
    ) -> TraceResult {
        trace_nearest(graph, viewport, y_bounds, self)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TraceResult {
    Point {
        x: f64,
        y: f64,
        curve: Option<usize>,
    },
    Undefined {
        x: f64,
        error: GraphError,
    },
}

impl TraceResult {
    pub fn x(&self) -> f64 {
        match self {
            TraceResult::Point { x, .. } | TraceResult::Undefined { x, .. } => *x,
        }
    }

    pub fn y(&self) -> Option<f64> {
        match self {
            TraceResult::Point { y, .. } => Some(*y),
            TraceResult::Undefined { .. } => None,
        }
    }

    pub fn curve(&self) -> Option<usize> {
        match self {
            TraceResult::Point { curve, .. } => *curve,
            TraceResult::Undefined { .. } => None,
        }
    }

    pub fn label(&self) -> String {
        match self {
            TraceResult::Point { x, y, .. } => format!(
                "x = {}, y = {}",
                format_coordinate(*x),
                format_coordinate(*y)
            ),
            TraceResult::Undefined { x, error } => format!(
                "x = {}, undefined ({})",
                format_coordinate(*x),
                error.message()
            ),
        }
    }
}

/// Evaluates the active graph at the cursor's horizontal fraction of the viewport.
pub fn trace_at(graph: &Graphing, viewport: &Viewport, fraction: f64) -> TraceResult {
    let fraction = clamp_fraction(fraction);
    let x = viewport.x_from_fraction(fraction);
    if graph.is_implicit(graph.active_equation()) {
        let (y_min, y_max) = implicit_y_bounds(*viewport);
        return match implicit_y_at_x(graph, graph.active_equation(), x, y_min, y_max) {
            Some(y) => TraceResult::Point { x, y, curve: None },
            None => TraceResult::Undefined {
                x,
                error: GraphError::Domain("no real point on this curve at this x".to_string()),
            },
        };
    }
    match graph.evaluate(x) {
        Ok(y) => TraceResult::Point { x, y, curve: None },
        Err(error) => TraceResult::Undefined { x, error },
    }
}

/// Finds the visible curve nearest to the cursor. With a vertical pointer fraction
/// the nearest curve is chosen by vertical distance; otherwise the active curve wins.
pub fn trace_nearest(
    graph: &Graphing,
    viewport: &Viewport,
    y_bounds: Option<(f64, f64)>,
    cursor: &TraceCursor,
) -> TraceResult {
    let x = viewport.x_from_fraction(cursor.x_fraction);
    let active = graph.active_equation();
    let target = match (cursor.y_fraction, y_bounds) {
        (Some(fraction), Some((low, high))) => Some(high - fraction * (high - low)),
        _ => None,
    };
    let mut best: Option<(f64, usize, f64, Option<f64>)> = None;
    let mut fallback_error: Option<GraphError> = None;
    for index in 0..graph.equation_count() {
        if !graph.is_equation_visible(index) {
            continue;
        }
        if graph.is_implicit(index) {
            let (low, high) = y_bounds.unwrap_or_else(|| implicit_y_bounds(*viewport));
            let target_y = match cursor.y_fraction {
                Some(fraction) => high - fraction * (high - low),
                None => (low + high) * 0.5,
            };
            if let Some((point_x, point_y)) =
                nearest_contour_point(graph, index, *viewport, low, high, x, target_y)
            {
                let score = match cursor.y_fraction {
                    Some(_) => {
                        let dx = (point_x - x) / viewport.span().max(1e-12);
                        let dy = (point_y - target_y) / (high - low).max(1e-12);
                        (dx * dx + dy * dy).sqrt()
                    }
                    None => {
                        if index == active {
                            -1.0
                        } else {
                            index as f64
                        }
                    }
                };
                if best.is_none_or(|(current, _, _, _)| score < current) {
                    best = Some((score, index, point_y, Some(point_x)));
                }
            } else if index == active {
                fallback_error = Some(GraphError::Domain(
                    "no real points in the current view".to_string(),
                ));
            }
            continue;
        }
        match graph.evaluate_equation(index, x) {
            Ok(y) => {
                let score = match (target, y_bounds) {
                    (Some(target), Some((low, high))) => {
                        let span = (high - low).abs().max(1e-12);
                        (y - target).abs() / span
                    }
                    _ => {
                        if index == active {
                            -1.0
                        } else {
                            index as f64
                        }
                    }
                };
                if best.is_none_or(|(current, _, _, _)| score < current) {
                    best = Some((score, index, y, None));
                }
            }
            Err(error) => {
                if fallback_error.is_none() || index == active {
                    fallback_error = Some(error);
                }
            }
        }
    }
    if let Some((_, index, y, point_x)) = best {
        TraceResult::Point {
            x: point_x.unwrap_or(x),
            y,
            curve: Some(index),
        }
    } else if let Some(error) = fallback_error {
        TraceResult::Undefined { x, error }
    } else {
        TraceResult::Undefined {
            x,
            error: GraphError::Parse("no visible equation to trace".to_string()),
        }
    }
}

fn clamp_fraction(fraction: f64) -> f64 {
    if fraction.is_finite() {
        fraction.clamp(0.0, 1.0)
    } else {
        0.5
    }
}

/// Formats a coordinate compactly for labels and range readouts.
pub fn format_coordinate(value: f64) -> String {
    if !value.is_finite() {
        return "undefined".to_string();
    }
    let value = if value == 0.0 { 0.0 } else { value };
    if value.abs() >= 1e6 || (value != 0.0 && value.abs() < 1e-4) {
        return format!("{value:.4e}");
    }
    let text = format!("{value:.4}");
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" || trimmed.is_empty() {
        "0".to_string()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trace_cursor_clamps_nudges_and_evaluates() {
        let mut cursor = TraceCursor::at_fraction(f64::NAN);
        assert_eq!(cursor.fraction(), 0.5);
        let mut graph = Graphing::new();
        graph.set_expression("x^2").unwrap();
        let viewport = Viewport::default();
        assert_eq!(
            cursor.trace(&graph, &viewport),
            TraceResult::Point {
                x: 0.0,
                y: 0.0,
                curve: None
            }
        );
        cursor.nudge(100);
        assert_eq!(cursor.fraction(), 1.0);
        cursor.nudge(-100);
        assert_eq!(cursor.fraction(), 0.0);
        assert_eq!(
            cursor.trace(&graph, &viewport),
            TraceResult::Point {
                x: -10.0,
                y: 100.0,
                curve: None
            }
        );
    }

    #[test]
    fn two_dimensional_nudges_follow_arrows_and_fine_steps() {
        let mut cursor = TraceCursor::at_point(0.5, 0.5);
        assert_eq!(cursor.y_fraction(), Some(0.5));
        cursor.nudge_2d(1, -1, false);
        assert!((cursor.fraction() - 0.52).abs() < 1e-9);
        assert!((cursor.y_fraction().unwrap() - 0.48).abs() < 1e-9);
        cursor.nudge_2d(1, 0, true);
        assert!((cursor.fraction() - (0.52 + TRACE_FINE_STEP_FRACTION)).abs() < 1e-9);
        let mut horizontal = TraceCursor::at_fraction(0.5);
        horizontal.nudge_2d(0, 1, false);
        assert_eq!(horizontal.y_fraction(), Some(0.52));
    }

    #[test]
    fn nearest_trace_picks_closest_visible_curve() {
        let mut graph = Graphing::new();
        graph.set_expression("0").unwrap();
        graph.add_equation("4").unwrap();
        let viewport = Viewport::from_ranges(-10.0, 10.0, -10.0, 10.0).unwrap();
        let bounds = Some((-10.0, 10.0));
        let near_zero = TraceCursor::at_point(0.5, 0.5);
        let hit = trace_nearest(&graph, &viewport, bounds, &near_zero);
        assert_eq!(hit.curve(), Some(0));
        assert_eq!(hit.y(), Some(0.0));
        let near_four = TraceCursor::at_point(0.5, 0.3);
        let hit = trace_nearest(&graph, &viewport, bounds, &near_four);
        assert_eq!(hit.curve(), Some(1));
        assert_eq!(hit.y(), Some(4.0));
        graph.toggle_equation_visibility(1);
        let hit = trace_nearest(&graph, &viewport, bounds, &near_four);
        assert_eq!(hit.curve(), Some(0));
        graph.toggle_equation_visibility(0);
        let hit = trace_nearest(&graph, &viewport, bounds, &near_four);
        assert!(matches!(hit, TraceResult::Undefined { .. }));
    }

    #[test]
    fn implicit_curve_trace_finds_nearest_contour_point_and_column_branch() {
        let mut graph = Graphing::new();
        graph.set_expression("x^2 + y^2 = 1").unwrap();
        let viewport = Viewport::from_ranges(-2.0, 2.0, -2.0, 2.0).unwrap();
        let cursor = TraceCursor::at_point(0.5, 0.1);
        let hit = trace_nearest(&graph, &viewport, Some((-2.0, 2.0)), &cursor);
        assert_eq!(hit.curve(), Some(0));
        let x = hit.x();
        let y = hit.y().expect("point trace on circle");
        assert!(x.abs() < 0.1, "x {x}");
        assert!((y - 1.0).abs() < 0.1, "y {y}");
        assert!((x * x + y * y - 1.0).abs() < 0.2);
        let column = trace_at(&graph, &viewport, 0.5);
        assert!(matches!(column, TraceResult::Point { .. }));
        assert!((column.y().unwrap() - 1.0).abs() < 1e-3);
        let outside = trace_at(&graph, &viewport, 0.0);
        assert!(matches!(outside, TraceResult::Undefined { .. }));
    }
}
