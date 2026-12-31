use super::ObliqueAsymptote;
use crate::calc::graphing::{Graphing, Viewport};

const REFINE_STEPS: u32 = 48;
const PROBE_MAGNITUDES: [f64; 3] = [1.0e4, 1.0e5, 1.0e6];

pub(super) fn vertical_asymptotes(
    graph: &Graphing,
    index: usize,
    viewport: Viewport,
    samples: &[f64],
    values: &[Option<f64>],
) -> Vec<f64> {
    if samples.len() < 2 {
        return Vec::new();
    }
    let mut magnitudes: Vec<f64> = values
        .iter()
        .flatten()
        .filter(|value| value.is_finite())
        .map(|value| value.abs())
        .collect();
    if magnitudes.is_empty() {
        return Vec::new();
    }
    magnitudes.sort_by(f64::total_cmp);
    let scale = magnitudes[magnitudes.len() / 2].max(1e-6);
    let threshold = (scale * 20.0).max(4.0);
    let mut asymptotes = Vec::new();
    let mut cursor = 0usize;
    while cursor < values.len() {
        if values[cursor].is_some() {
            cursor += 1;
            continue;
        }
        let start = cursor;
        while cursor < values.len() && values[cursor].is_none() {
            cursor += 1;
        }
        let end = cursor - 1;
        if start > 0
            && let Some(neighbor) = values[start - 1]
            && blows_up(graph, index, samples[start - 1], neighbor, samples[start])
        {
            push_asymptote(&mut asymptotes, samples[start], viewport);
        }
        if end + 1 < values.len()
            && let Some(neighbor) = values[end + 1]
            && blows_up(graph, index, samples[end + 1], neighbor, samples[end])
        {
            push_asymptote(&mut asymptotes, samples[end], viewport);
        }
    }
    for pair in 0..samples.len().saturating_sub(1) {
        let (Some(left), Some(right)) = (values[pair], values[pair + 1]) else {
            continue;
        };
        if (left < 0.0) == (right < 0.0) || left.abs() <= threshold || right.abs() <= threshold {
            continue;
        }
        let mut low = samples[pair];
        let mut high = samples[pair + 1];
        let low_sign = left < 0.0;
        let mut final_value = Some(left);
        let mut is_pole = false;
        for _ in 0..REFINE_STEPS {
            let mid = (low + high) * 0.5;
            match graph.evaluate_equation(index, mid) {
                Ok(value) if value.is_finite() && value != 0.0 => {
                    if (value < 0.0) == low_sign {
                        low = mid;
                    } else {
                        high = mid;
                    }
                    if value.abs() > left.abs().max(right.abs()) * 10.0 {
                        is_pole = true;
                    }
                    final_value = Some(value);
                }
                _ => {
                    is_pole = true;
                    final_value = None;
                    break;
                }
            }
        }
        let pole_x = (low + high) * 0.5;
        let residual_large = match final_value {
            Some(value) => value.abs() > left.abs().max(right.abs()) * 10.0,
            None => true,
        };
        if is_pole || residual_large {
            push_asymptote(&mut asymptotes, pole_x, viewport);
        }
    }
    asymptotes.sort_by(f64::total_cmp);
    asymptotes
}

fn blows_up(graph: &Graphing, index: usize, defined_x: f64, neighbor: f64, target_x: f64) -> bool {
    let probe_x = target_x + (defined_x - target_x) * 1e-6;
    match graph.evaluate_equation(index, probe_x) {
        Ok(value) if value.is_finite() => {
            let magnitude = value.abs();
            magnitude > neighbor.abs() * 3.0 && magnitude > 5.0
        }
        _ => false,
    }
}

fn push_asymptote(asymptotes: &mut Vec<f64>, x: f64, viewport: Viewport) {
    if !x.is_finite() || !viewport.contains_x(x) {
        return;
    }
    let tolerance = viewport.span() * 1e-4;
    if asymptotes
        .iter()
        .any(|existing| (existing - x).abs() <= tolerance)
    {
        return;
    }
    asymptotes.push(x);
}

pub(super) fn horizontal_oblique_asymptotes(
    graph: &Graphing,
    index: usize,
) -> (Vec<f64>, Vec<ObliqueAsymptote>) {
    let mut horizontal = Vec::new();
    let mut oblique = Vec::new();
    for sign in [1.0, -1.0] {
        let points: Option<Vec<(f64, f64)>> = PROBE_MAGNITUDES
            .iter()
            .map(|magnitude| {
                let x = magnitude * sign;
                graph
                    .evaluate_equation(index, x)
                    .ok()
                    .filter(|value| value.is_finite())
                    .map(|y| (x, y))
            })
            .collect();
        let Some(points) = points else {
            continue;
        };
        let (x1, y1) = points[0];
        let (x2, y2) = points[1];
        let (x3, y3) = points[2];
        let delta2 = (y3 - y2).abs();
        let delta1 = (y2 - y1).abs();
        let limit_tolerance = 1e-4 * (1.0 + y3.abs().max(y2.abs()));
        if delta2 <= limit_tolerance && delta1 <= limit_tolerance * 20.0 {
            let limit = if y3.abs() < 1e-5 { 0.0 } else { y3 };
            push_limit(&mut horizontal, limit);
            continue;
        }
        if x3 == x2 {
            continue;
        }
        let slope = (y3 - y2) / (x3 - x2);
        if !slope.is_finite() || slope.abs() <= 1e-3 || slope.abs() > 1e8 {
            continue;
        }
        let intercept = y3 - slope * x3;
        let predicted = slope * x1 + intercept;
        let error = (predicted - y1).abs();
        let tolerance = 1e-3 * (1.0 + y1.abs().max(y2.abs()));
        if !intercept.is_finite() || error > tolerance {
            continue;
        }
        let asymptote = ObliqueAsymptote {
            slope: clean(slope),
            intercept: clean(intercept),
        };
        if !oblique.iter().any(|existing: &ObliqueAsymptote| {
            (existing.slope - asymptote.slope).abs() <= 1e-2
                && (existing.intercept - asymptote.intercept).abs() <= 1e-2
        }) {
            oblique.push(asymptote);
        }
    }
    (horizontal, oblique)
}

fn push_limit(limits: &mut Vec<f64>, value: f64) {
    if !value.is_finite() {
        return;
    }
    let tolerance = 1e-4 * (1.0 + value.abs());
    if limits
        .iter()
        .any(|existing| (existing - value).abs() <= tolerance)
    {
        return;
    }
    limits.push(value);
}

fn clean(value: f64) -> f64 {
    if value.abs() < 1e-6 { 0.0 } else { value }
}
