use super::{ANALYSIS_SAMPLES, AnalysisPoint, FunctionAnalysis, Interval};
use crate::calc::graphing::implicit::{contour_points, implicit_y_bounds};
use crate::calc::graphing::{Graphing, Viewport};

pub(crate) fn analyze_implicit(
    graph: &Graphing,
    index: usize,
    viewport: Viewport,
) -> FunctionAnalysis {
    let (y_min, y_max) = implicit_y_bounds(viewport);
    let points = contour_points(graph, index, viewport, y_min, y_max);
    if points.is_empty() {
        return FunctionAnalysis {
            sample_count: ANALYSIS_SAMPLES,
            undefined_count: ANALYSIS_SAMPLES,
            implicit: true,
            error: Some("no real points in the current view".to_string()),
            ..FunctionAnalysis::default()
        };
    }
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut min_point = points[0];
    let mut max_point = points[0];
    for (x, y) in points {
        if x < min_x {
            min_x = x;
        }
        if x > max_x {
            max_x = x;
        }
        if y < min_y {
            min_y = y;
            min_point = (x, y);
        }
        if y > max_y {
            max_y = y;
            max_point = (x, y);
        }
    }
    let zeros = roots_along_x(graph, index, viewport, 0.0);
    let y_intercepts = roots_along_y(graph, index, y_min, y_max, 0.0);
    let y_intercept = pick_intercept(&y_intercepts);
    let domain = if max_x > min_x {
        vec![Interval::new(min_x, max_x)]
    } else {
        vec![Interval::new(min_x, min_x)]
    };
    FunctionAnalysis {
        y_intercept,
        zeros,
        undefined_count: 0,
        sample_count: ANALYSIS_SAMPLES,
        sampled_min: Some(min_y),
        sampled_max: Some(max_y),
        comparison: None,
        y_intercepts,
        domain,
        range: Some((min_y, max_y)),
        minima: vec![AnalysisPoint {
            x: min_point.0,
            y: min_point.1,
        }],
        maxima: vec![AnalysisPoint {
            x: max_point.0,
            y: max_point.1,
        }],
        inflection_points: Vec::new(),
        vertical_asymptotes: Vec::new(),
        horizontal_asymptotes: Vec::new(),
        oblique_asymptotes: Vec::new(),
        parity: super::Parity::Unknown,
        period: None,
        monotonic: Vec::new(),
        comparison_intervals: Vec::new(),
        implicit: true,
        error: None,
    }
}

fn roots_along_x(graph: &Graphing, index: usize, viewport: Viewport, y: f64) -> Vec<f64> {
    super::find_roots_1d(
        |x| {
            graph
                .evaluate_at(index, x, y)
                .ok()
                .filter(|value| value.is_finite())
        },
        viewport.x_min(),
        viewport.x_max(),
        ANALYSIS_SAMPLES,
    )
}

fn roots_along_y(graph: &Graphing, index: usize, y_min: f64, y_max: f64, x: f64) -> Vec<f64> {
    super::find_roots_1d(
        |y| {
            graph
                .evaluate_at(index, x, y)
                .ok()
                .filter(|value| value.is_finite())
        },
        y_min,
        y_max,
        ANALYSIS_SAMPLES,
    )
}

fn pick_intercept(intercepts: &[f64]) -> Option<f64> {
    intercepts.iter().copied().reduce(|best, value| {
        let best_abs = best.abs();
        let value_abs = value.abs();
        if value_abs < best_abs - 1e-9 || ((value_abs - best_abs).abs() <= 1e-9 && value > best) {
            value
        } else {
            best
        }
    })
}
