use super::AnalysisPoint;
use crate::calc::graphing::{Graphing, Viewport};

const MAX_ROOTS: usize = 16;
const MAX_EXTREMA: usize = 16;
const MAX_INFLECTIONS: usize = 16;
const REFINE_STEPS: u32 = 48;
const GOLDEN_STEPS: u32 = 64;
const INVERSE_PHI: f64 = 0.618_033_988_749_894_9;

pub(super) fn find_zeros(
    graph: &Graphing,
    index: usize,
    viewport: Viewport,
    samples: &[f64],
    values: &[Option<f64>],
) -> Vec<f64> {
    let mut eval = |x: f64| {
        graph
            .evaluate_equation(index, x)
            .ok()
            .filter(|value| value.is_finite())
    };
    let mut roots = Vec::new();
    for (x, value) in samples.iter().zip(values.iter()) {
        if let Some(value) = value
            && value.abs() <= 1e-12
        {
            push_root(&mut roots, *x, viewport);
        }
    }
    for pair in 0..samples.len().saturating_sub(1) {
        let (Some(left), Some(right)) = (values[pair], values[pair + 1]) else {
            continue;
        };
        if left == 0.0 || right == 0.0 || (left < 0.0) == (right < 0.0) {
            continue;
        }
        if let Some(root) = bisect_root(&mut eval, samples[pair], samples[pair + 1], left, right) {
            push_root(&mut roots, root, viewport);
        }
    }
    for i in 1..samples.len().saturating_sub(1) {
        let (Some(left), Some(mid), Some(right)) = (values[i - 1], values[i], values[i + 1]) else {
            continue;
        };
        let mid_abs = mid.abs();
        if mid_abs > left.abs()
            || mid_abs > right.abs()
            || (mid_abs == left.abs() && mid_abs == right.abs())
        {
            continue;
        }
        if let Some((root, residual)) = golden_min_abs(&mut eval, samples[i - 1], samples[i + 1]) {
            let scale = 1.0 + left.abs().max(right.abs()).min(1e6);
            if residual <= 1e-10 * scale {
                push_root(&mut roots, root, viewport);
            }
        }
    }
    roots.sort_by(f64::total_cmp);
    roots.truncate(MAX_ROOTS);
    roots
}

fn push_root(roots: &mut Vec<f64>, root: f64, viewport: Viewport) {
    let tolerance = viewport.span() * 1e-4;
    if roots
        .iter()
        .any(|existing| (existing - root).abs() <= tolerance)
    {
        return;
    }
    if !viewport.contains_x(root) {
        return;
    }
    if roots.len() < MAX_ROOTS {
        roots.push(root);
    }
}

pub(super) fn find_extrema(
    graph: &Graphing,
    index: usize,
    viewport: Viewport,
    samples: &[f64],
    values: &[Option<f64>],
) -> (Vec<AnalysisPoint>, Vec<AnalysisPoint>) {
    let mut eval = |x: f64| {
        graph
            .evaluate_equation(index, x)
            .ok()
            .filter(|value| value.is_finite())
    };
    let mut minima = Vec::new();
    let mut maxima = Vec::new();
    for i in 1..samples.len().saturating_sub(1) {
        let (Some(prev), Some(curr), Some(next)) = (values[i - 1], values[i], values[i + 1]) else {
            continue;
        };
        let is_min = curr <= prev && curr <= next && (curr < prev || curr < next);
        let is_max = curr >= prev && curr >= next && (curr > prev || curr > next);
        if is_min == is_max {
            continue;
        }
        let point = golden_extreme(&mut eval, samples[i - 1], samples[i + 1], is_max).unwrap_or(
            AnalysisPoint {
                x: samples[i],
                y: curr,
            },
        );
        if !point.x.is_finite() || !point.y.is_finite() || !viewport.contains_x(point.x) {
            continue;
        }
        let target = if is_min { &mut minima } else { &mut maxima };
        push_point(target, point, viewport, MAX_EXTREMA);
    }
    minima.sort_by(|a, b| a.x.total_cmp(&b.x));
    maxima.sort_by(|a, b| a.x.total_cmp(&b.x));
    (minima, maxima)
}

fn push_point(
    points: &mut Vec<AnalysisPoint>,
    point: AnalysisPoint,
    viewport: Viewport,
    max: usize,
) {
    let tolerance = viewport.span() * 1e-4;
    if points
        .iter()
        .any(|existing| (existing.x - point.x).abs() <= tolerance)
    {
        return;
    }
    if points.len() < max {
        points.push(point);
    }
}

pub(super) fn find_inflections(
    graph: &Graphing,
    index: usize,
    viewport: Viewport,
    samples: &[f64],
    values: &[Option<f64>],
) -> Vec<AnalysisPoint> {
    let count = samples.len();
    let mut second = vec![None; count];
    for i in 1..count.saturating_sub(1) {
        let (Some(a), Some(b), Some(c)) = (values[i - 1], values[i], values[i + 1]) else {
            continue;
        };
        let slope_left = b - a;
        let slope_right = c - b;
        let ratio_guard = match (slope_left.abs(), slope_right.abs()) {
            (left, right) if left > 0.0 && right > 0.0 => left.max(right) / left.min(right) > 1e6,
            _ => false,
        };
        if ratio_guard {
            continue;
        }
        second[i] = Some(c - 2.0 * b + a);
    }
    let mut last: Option<(usize, f64)> = None;
    let mut points = Vec::new();
    for i in 1..count.saturating_sub(1) {
        let Some(value) = second[i] else {
            last = None;
            continue;
        };
        if value.abs() <= 1e-14 {
            continue;
        }
        if let Some((previous_index, previous)) = last
            && (previous < 0.0) != (value < 0.0)
        {
            let weight = previous.abs() / (previous.abs() + value.abs());
            let x = samples[previous_index] + (samples[i] - samples[previous_index]) * weight;
            if let Ok(y) = graph.evaluate_equation(index, x)
                && y.is_finite()
                && viewport.contains_x(x)
            {
                push_point(
                    &mut points,
                    AnalysisPoint { x, y },
                    viewport,
                    MAX_INFLECTIONS,
                );
            }
        }
        last = Some((i, value));
    }
    points.sort_by(|a, b| a.x.total_cmp(&b.x));
    points
}

/// Finds roots of a scalar residual along a line, including even-multiplicity roots.
pub(crate) fn find_roots_1d(
    mut eval: impl FnMut(f64) -> Option<f64>,
    min: f64,
    max: f64,
    samples: usize,
) -> Vec<f64> {
    if !min.is_finite() || !max.is_finite() || max <= min || samples < 2 {
        return Vec::new();
    }
    let count = samples.max(2);
    let xs: Vec<f64> = (0..count)
        .map(|i| min + (max - min) * i as f64 / (count - 1) as f64)
        .collect();
    let values: Vec<Option<f64>> = xs
        .iter()
        .map(|&x| eval(x).filter(|value| value.is_finite()))
        .collect();
    let tolerance = (max - min) * 1e-4;
    let mut roots = Vec::new();
    let mut push = |root: f64| {
        if root.is_finite()
            && roots
                .iter()
                .all(|existing: &f64| (existing - root).abs() > tolerance)
            && roots.len() < MAX_ROOTS
        {
            roots.push(root);
        }
    };
    for (&x, value) in xs.iter().zip(values.iter()) {
        if let Some(value) = value
            && value.abs() <= 1e-12
        {
            push(x);
        }
    }
    for i in 0..count - 1 {
        let (Some(left), Some(right)) = (values[i], values[i + 1]) else {
            continue;
        };
        if left == 0.0 || right == 0.0 || (left < 0.0) == (right < 0.0) {
            continue;
        }
        if let Some(root) = bisect_root(&mut eval, xs[i], xs[i + 1], left, right) {
            push(root);
        }
    }
    for i in 1..count.saturating_sub(1) {
        let (Some(left), Some(mid), Some(right)) = (values[i - 1], values[i], values[i + 1]) else {
            continue;
        };
        let mid_abs = mid.abs();
        if mid_abs > left.abs()
            || mid_abs > right.abs()
            || (mid_abs == left.abs() && mid_abs == right.abs())
        {
            continue;
        }
        if let Some((root, residual)) = golden_min_abs(&mut eval, xs[i - 1], xs[i + 1]) {
            let scale = 1.0 + left.abs().max(right.abs()).min(1e6);
            if residual <= 1e-10 * scale {
                push(root);
            }
        }
    }
    roots.sort_by(f64::total_cmp);
    roots
}

fn bisect_root(
    eval: &mut impl FnMut(f64) -> Option<f64>,
    left_x: f64,
    right_x: f64,
    left_y: f64,
    right_y: f64,
) -> Option<f64> {
    let mut low = left_x;
    let mut high = right_x;
    let mut low_value = left_y;
    for _ in 0..REFINE_STEPS {
        let mid = (low + high) * 0.5;
        let value = eval(mid)?;
        if value == 0.0 {
            return Some(mid);
        }
        if (value < 0.0) == (low_value < 0.0) {
            low = mid;
            low_value = value;
        } else {
            high = mid;
        }
    }
    let root = (low + high) * 0.5;
    let value = eval(root)?;
    let scale = 1.0 + left_y.abs().max(right_y.abs()).min(1e6);
    (value.abs() <= 1e-6 * scale).then_some(root)
}

fn golden_min_abs(
    eval: &mut impl FnMut(f64) -> Option<f64>,
    left: f64,
    right: f64,
) -> Option<(f64, f64)> {
    let mut low = left;
    let mut high = right;
    let mut c = high - INVERSE_PHI * (high - low);
    let mut d = low + INVERSE_PHI * (high - low);
    let mut fc = eval(c)?.abs();
    let mut fd = eval(d)?.abs();
    for _ in 0..GOLDEN_STEPS {
        if fc < fd {
            high = d;
            d = c;
            fd = fc;
            c = high - INVERSE_PHI * (high - low);
            fc = eval(c)?.abs();
        } else {
            low = c;
            c = d;
            fc = fd;
            d = low + INVERSE_PHI * (high - low);
            fd = eval(d)?.abs();
        }
    }
    let x = (low + high) * 0.5;
    let value = eval(x)?.abs();
    Some((x, value))
}

fn golden_extreme(
    eval: &mut impl FnMut(f64) -> Option<f64>,
    left: f64,
    right: f64,
    find_max: bool,
) -> Option<AnalysisPoint> {
    let score = |eval: &mut dyn FnMut(f64) -> Option<f64>, x: f64| -> Option<f64> {
        let value = eval(x)?;
        Some(if find_max { -value } else { value })
    };
    let mut low = left;
    let mut high = right;
    let mut c = high - INVERSE_PHI * (high - low);
    let mut d = low + INVERSE_PHI * (high - low);
    let mut fc = score(eval, c)?;
    let mut fd = score(eval, d)?;
    for _ in 0..GOLDEN_STEPS {
        if fc < fd {
            high = d;
            d = c;
            fd = fc;
            c = high - INVERSE_PHI * (high - low);
            fc = score(eval, c)?;
        } else {
            low = c;
            c = d;
            fc = fd;
            d = low + INVERSE_PHI * (high - low);
            fd = score(eval, d)?;
        }
    }
    let x = (low + high) * 0.5;
    let y = eval(x)?;
    Some(AnalysisPoint { x, y })
}
