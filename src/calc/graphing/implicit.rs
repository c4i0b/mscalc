use super::{Graphing, Viewport};

const CELLS_X: usize = 48;
const CELLS_Y: usize = 36;
const COLUMN_SAMPLES: usize = 129;

pub(super) fn implicit_y_bounds(viewport: Viewport) -> (f64, f64) {
    if let Some((min, max)) = viewport.y_range().bounds() {
        return (min, max);
    }
    let half = (viewport.span() * 0.5).abs().max(1e-6);
    (-half, half)
}

/// Marching-squares zero contour for an implicit equation, returned as segments in
/// normalized plot fractions `(x, y)` where y grows downward.
pub(super) fn implicit_segments(
    graph: &Graphing,
    index: usize,
    viewport: Viewport,
    y_min: f64,
    y_max: f64,
) -> Vec<((f32, f32), (f32, f32))> {
    if !y_min.is_finite() || !y_max.is_finite() || y_max <= y_min {
        return Vec::new();
    }
    let mut values = vec![None; (CELLS_X + 1) * (CELLS_Y + 1)];
    for iy in 0..=CELLS_Y {
        let y = y_max - (iy as f64 / CELLS_Y as f64) * (y_max - y_min);
        for ix in 0..=CELLS_X {
            let x = viewport.x_from_fraction(ix as f64 / CELLS_X as f64);
            let value = graph
                .evaluate_at(index, x, y)
                .ok()
                .filter(|value| value.is_finite());
            values[iy * (CELLS_X + 1) + ix] = value;
        }
    }
    let mut segments = Vec::new();
    let at = |ix: usize, iy: usize| values[iy * (CELLS_X + 1) + ix];
    for iy in 0..CELLS_Y {
        for ix in 0..CELLS_X {
            let corners = [
                at(ix, iy),
                at(ix + 1, iy),
                at(ix + 1, iy + 1),
                at(ix, iy + 1),
            ];
            let (Some(a), Some(b), Some(c), Some(d)) =
                (corners[0], corners[1], corners[2], corners[3])
            else {
                continue;
            };
            let mut points = Vec::with_capacity(4);
            let edges = [(a, b, 0), (b, c, 1), (c, d, 2), (d, a, 3)];
            for (start, end, edge) in edges {
                if (start < 0.0) == (end < 0.0) || start == end {
                    continue;
                }
                let t = (start / (start - end)).clamp(0.0, 1.0);
                let (fx, fy) = edge_point(ix, iy, edge, t);
                points.push((fx, fy));
            }
            if points.len() == 2 {
                segments.push((points[0], points[1]));
            } else if points.len() == 4 {
                segments.push((points[0], points[1]));
                segments.push((points[2], points[3]));
            }
        }
    }
    segments
}

fn edge_point(ix: usize, iy: usize, edge: usize, t: f64) -> (f32, f32) {
    let (fx, fy) = match edge {
        0 => (ix as f64 + t, iy as f64),
        1 => (ix as f64 + 1.0, iy as f64 + t),
        2 => (ix as f64 + 1.0 - t, iy as f64 + 1.0),
        _ => (ix as f64, iy as f64 + 1.0 - t),
    };
    ((fx / CELLS_X as f64) as f32, (fy / CELLS_Y as f64) as f32)
}

/// Samples contour endpoints in data coordinates for trace, table and analysis.
pub(super) fn contour_points(
    graph: &Graphing,
    index: usize,
    viewport: Viewport,
    y_min: f64,
    y_max: f64,
) -> Vec<(f64, f64)> {
    implicit_segments(graph, index, viewport, y_min, y_max)
        .into_iter()
        .flat_map(|(a, b)| [a, b])
        .map(|(fx, fy)| {
            (
                viewport.x_from_fraction(fx as f64),
                y_max - fy as f64 * (y_max - y_min),
            )
        })
        .collect()
}

/// Projects the cursor target onto the nearest contour segment.
pub(super) fn nearest_contour_point(
    graph: &Graphing,
    index: usize,
    viewport: Viewport,
    y_min: f64,
    y_max: f64,
    target_x: f64,
    target_y: f64,
) -> Option<(f64, f64)> {
    if y_max <= y_min || !y_min.is_finite() || !y_max.is_finite() {
        return None;
    }
    let target_fx = viewport.x_to_fraction(target_x);
    let target_fy = (y_max - target_y) / (y_max - y_min);
    if !target_fx.is_finite() || !target_fy.is_finite() {
        return None;
    }
    let mut best: Option<(f64, f64, f64)> = None;
    for ((ax, ay), (bx, by)) in implicit_segments(graph, index, viewport, y_min, y_max) {
        let (ax, ay, bx, by) = (ax as f64, ay as f64, bx as f64, by as f64);
        let dx = bx - ax;
        let dy = by - ay;
        let length_sq = dx * dx + dy * dy;
        let t = if length_sq <= f64::EPSILON {
            0.0
        } else {
            (((target_fx - ax) * dx + (target_fy - ay) * dy) / length_sq).clamp(0.0, 1.0)
        };
        let px = ax + t * dx;
        let py = ay + t * dy;
        let distance = (px - target_fx).powi(2) + (py - target_fy).powi(2);
        if best.is_none_or(|(current, _, _)| distance < current) {
            best = Some((distance, px, py));
        }
    }
    best.map(|(_, px, py)| (viewport.x_from_fraction(px), y_max - py * (y_max - y_min)))
}

/// Returns the y value on an implicit curve at vertical line `x`, choosing the
/// branch nearest zero (preferring the positive branch on a tie).
pub(super) fn implicit_y_at_x(
    graph: &Graphing,
    index: usize,
    x: f64,
    y_min: f64,
    y_max: f64,
) -> Option<f64> {
    if !x.is_finite() || !y_min.is_finite() || !y_max.is_finite() || y_max <= y_min {
        return None;
    }
    let roots = super::analysis::find_roots_1d(
        |y| {
            graph
                .evaluate_at(index, x, y)
                .ok()
                .filter(|value| value.is_finite())
        },
        y_min,
        y_max,
        COLUMN_SAMPLES,
    );
    let mut best: Option<f64> = None;
    for root in roots {
        match best {
            None => best = Some(root),
            Some(current) => {
                let root_abs = root.abs();
                let current_abs = current.abs();
                if root_abs < current_abs - 1e-9
                    || ((root_abs - current_abs).abs() <= 1e-9 && root > current)
                {
                    best = Some(root);
                }
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_circle_produces_contour_segments_inside_the_box() {
        let mut graph = Graphing::new();
        graph.set_expression("x^2 + y^2 = 1").unwrap();
        let viewport = Viewport::from_ranges(-2.0, 2.0, -2.0, 2.0).unwrap();
        let segments = implicit_segments(&graph, 0, viewport, -2.0, 2.0);
        assert!(segments.len() > 40);
        for ((x0, y0), (x1, y1)) in segments {
            assert!((0.0..=1.0).contains(&x0) && (0.0..=1.0).contains(&y0));
            assert!((0.0..=1.0).contains(&x1) && (0.0..=1.0).contains(&y1));
            assert!((x0 - x1).abs() > 0.0 || (y0 - y1).abs() > 0.0);
        }
    }

    #[test]
    fn degenerate_bounds_or_undefined_values_are_skipped() {
        let mut graph = Graphing::new();
        graph.set_expression("x^2 + y^2 = 1").unwrap();
        let viewport = Viewport::default();
        assert!(implicit_segments(&graph, 0, viewport, 1.0, 1.0).is_empty());
        graph.set_expression("1/0 = y").unwrap();
        assert!(implicit_segments(&graph, 0, viewport, -1.0, 1.0).is_empty());
    }

    #[test]
    fn nearest_contour_point_tracks_circle_and_column_roots_find_branches() {
        let mut graph = Graphing::new();
        graph.set_expression("x^2 + y^2 = 1").unwrap();
        let viewport = Viewport::from_ranges(-2.0, 2.0, -2.0, 2.0).unwrap();
        let (x, y) = nearest_contour_point(&graph, 0, viewport, -2.0, 2.0, 0.0, 3.0)
            .expect("nearest circle point");
        assert!((x - 0.0).abs() < 0.08, "x {x}");
        assert!((y - 1.0).abs() < 0.08, "y {y}");
        let y_at_zero = implicit_y_at_x(&graph, 0, 0.0, -2.0, 2.0).unwrap();
        assert!((y_at_zero - 1.0).abs() < 1e-3, "y {y_at_zero}");
        let y_at_half = implicit_y_at_x(&graph, 0, 0.5, -2.0, 2.0).unwrap();
        assert!((y_at_half - 0.75_f64.sqrt()).abs() < 1e-3);
        assert!(implicit_y_at_x(&graph, 0, 2.0, -2.0, 2.0).is_none());
    }
}
