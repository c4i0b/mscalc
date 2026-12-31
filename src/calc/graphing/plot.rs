use super::YRange;
use super::{Graphing, Viewport};

/// Number of samples used to draw curves and to resolve automatic y bounds.
pub const PLOT_SAMPLES: usize = 321;

/// Robust y bounds for sampled points. Extreme outliers such as asymptote spikes are
/// trimmed with a quartile fence before adding visual padding.
pub fn auto_y_range(points: &[Option<(f64, f64)>]) -> Option<(f64, f64)> {
    let mut ys: Vec<f64> = points
        .iter()
        .filter_map(|point| point.map(|(_, y)| y))
        .filter(|y| y.is_finite())
        .collect();
    if ys.is_empty() {
        return None;
    }
    ys.sort_by(f64::total_cmp);
    let (mut y_min, mut y_max) = robust_bounds(&ys);
    if !y_min.is_finite() || !y_max.is_finite() || y_max < y_min {
        return None;
    }
    if (y_max - y_min) < 1e-9 {
        let pad = (y_max.abs() * 0.1).max(1.0);
        y_min -= pad;
        y_max += pad;
    }
    let span = y_max - y_min;
    if !span.is_finite() || span <= 0.0 {
        return None;
    }
    let padding = span * 0.08;
    let low = y_min - padding;
    let high = y_max + padding;
    if !low.is_finite() || !high.is_finite() || high <= low {
        return None;
    }
    Some((low, high))
}

fn robust_bounds(sorted: &[f64]) -> (f64, f64) {
    let last = *sorted.last().unwrap_or(&0.0);
    if sorted.len() < 4 {
        return (sorted[0], last);
    }
    let q1 = quantile(sorted, 0.25);
    let q3 = quantile(sorted, 0.75);
    let iqr = q3 - q1;
    if !iqr.is_finite() || iqr <= 0.0 {
        return (q1, q3);
    }
    let low_fence = q1 - 1.5 * iqr;
    let high_fence = q3 + 1.5 * iqr;
    let mut low = None;
    let mut high = None;
    for &y in sorted {
        if y >= low_fence && y <= high_fence {
            low = Some(low.map_or(y, |current: f64| current.min(y)));
            high = Some(high.map_or(y, |current: f64| current.max(y)));
        }
    }
    match (low, high) {
        (Some(low), Some(high)) => (low, high),
        _ => (q1, q3),
    }
}

fn quantile(sorted: &[f64], q: f64) -> f64 {
    let position = q * (sorted.len() - 1) as f64;
    let lower = position.floor() as usize;
    let upper = position.ceil() as usize;
    let weight = position - lower as f64;
    sorted[lower] + (sorted[upper] - sorted[lower]) * weight
}

/// Maps a y value to a top-down fraction: 0 at `y_max`, 1 at `y_min`.
pub fn y_to_fraction(y: f64, y_min: f64, y_max: f64) -> f64 {
    (y_max - y) / (y_max - y_min)
}

/// Number of ordered curve colors in the graphing palette.
pub const EQUATION_PALETTE_LEN: usize = 14;

/// Official-like 14-color graph palette. Index 0 is blue and index 1 is green.
pub const EQUATION_PALETTE_LIGHT: [(u8, u8, u8); EQUATION_PALETTE_LEN] = [
    (0, 103, 192),
    (16, 124, 16),
    (196, 43, 28),
    (190, 90, 0),
    (136, 23, 152),
    (0, 122, 128),
    (194, 65, 110),
    (98, 84, 160),
    (109, 130, 0),
    (0, 153, 188),
    (232, 120, 0),
    (150, 60, 40),
    (80, 80, 80),
    (200, 50, 160),
];

pub const EQUATION_PALETTE_DARK: [(u8, u8, u8); EQUATION_PALETTE_LEN] = [
    (76, 194, 255),
    (80, 200, 120),
    (255, 99, 71),
    (255, 170, 60),
    (200, 120, 255),
    (60, 210, 200),
    (255, 130, 170),
    (150, 155, 255),
    (180, 200, 80),
    (80, 220, 255),
    (255, 190, 80),
    (210, 140, 110),
    (170, 170, 170),
    (255, 120, 220),
];

/// RGB palette for equation curves, alternating light and dark theme variants.
pub fn equation_rgb(index: usize, dark: bool) -> (u8, u8, u8) {
    let palette = if dark {
        &EQUATION_PALETTE_DARK
    } else {
        &EQUATION_PALETTE_LIGHT
    };
    palette[index % palette.len()]
}

/// Maps a sampled point into normalized plot fractions, dropping non-finite points
/// and extreme vertical outliers.
pub fn normalize_point(
    viewport: super::Viewport,
    point: Option<(f64, f64)>,
    y_min: f64,
    y_max: f64,
) -> Option<(f64, f64)> {
    let (x, y) = point?;
    if !x.is_finite() || !y.is_finite() {
        return None;
    }
    let x_fraction = viewport.x_to_fraction(x);
    let y_fraction = y_to_fraction(y, y_min, y_max);
    if !x_fraction.is_finite() || !y_fraction.is_finite() || y_fraction.abs() > 1000.0 {
        return None;
    }
    Some((x_fraction, y_fraction))
}

/// Clips a normalized segment to the unit square with Liang-Barsky clipping.
pub fn clip_segment(start: (f64, f64), end: (f64, f64)) -> Option<((f64, f64), (f64, f64))> {
    let ((x0, y0), (x1, y1)) = (start, end);
    if ![x0, y0, x1, y1].iter().all(|value| value.is_finite()) {
        return None;
    }
    let dx = x1 - x0;
    let dy = y1 - y0;
    if !dx.is_finite() || !dy.is_finite() {
        return None;
    }
    let mut t0 = 0.0_f64;
    let mut t1 = 1.0_f64;
    let checks = [(-dx, x0), (dx, 1.0 - x0), (-dy, y0), (dy, 1.0 - y0)];
    for (p, q) in checks {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
            continue;
        }
        let r = q / p;
        if p < 0.0 {
            if r > t1 {
                return None;
            }
            if r > t0 {
                t0 = r;
            }
        } else {
            if r < t0 {
                return None;
            }
            if r < t1 {
                t1 = r;
            }
        }
    }
    Some(((x0 + t0 * dx, y0 + t0 * dy), (x0 + t1 * dx, y0 + t1 * dy)))
}

/// Resolves automatic y bounds from already sampled equations.
pub fn auto_y_range_from_samples(
    graph: &Graphing,
    viewport: Viewport,
    samples: &[Vec<Option<(f64, f64)>>],
) -> Option<(f64, f64)> {
    let combined: Vec<_> = samples
        .iter()
        .enumerate()
        .filter(|(index, _)| graph.is_equation_visible(*index))
        .flat_map(|(_, points)| points.iter().copied())
        .collect();
    if let Some(range) = auto_y_range(&combined) {
        return Some(range);
    }
    if graph.has_visible_implicit() && viewport.span().is_finite() && viewport.span() > 0.0 {
        let half = viewport.span() / 2.0;
        return Some((-half, half));
    }
    None
}

/// Robust automatic y bounds for `graph` across `viewport`.
pub fn auto_y_range_for(graph: &Graphing, viewport: Viewport) -> Option<(f64, f64)> {
    let samples = graph.sample_all(viewport.x_min(), viewport.x_max(), PLOT_SAMPLES);
    auto_y_range_from_samples(graph, viewport, &samples)
}

/// Resolves the visible y range, preferring manual bounds over the live automatic one.
pub fn resolved_y_range(
    graph: &Graphing,
    viewport: Viewport,
    y_range: YRange,
) -> Option<(f64, f64)> {
    y_range.resolve(auto_y_range_for(graph, viewport))
}
