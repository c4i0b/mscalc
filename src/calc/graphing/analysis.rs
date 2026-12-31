use super::{CompareOp, Graphing, Viewport};
use crate::calc::AngleUnit;

mod asymptotes;
mod implicit_analysis;
mod search;

#[cfg(test)]
mod tests;

pub(super) use search::find_roots_1d;

/// Number of x samples used by the function analysis.
pub const ANALYSIS_SAMPLES: usize = 321;
const MAX_INTERVALS: usize = 24;

/// Closed interval within the visible x range.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Interval {
    pub min: f64,
    pub max: f64,
}

impl Interval {
    pub fn new(min: f64, max: f64) -> Self {
        Self { min, max }
    }

    pub fn width(&self) -> f64 {
        self.max - self.min
    }
}

/// A sampled and refined point on the analyzed curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnalysisPoint {
    pub x: f64,
    pub y: f64,
}

/// Slope-intercept form of an oblique asymptote `y = slope * x + intercept`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObliqueAsymptote {
    pub slope: f64,
    pub intercept: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Parity {
    Even,
    Odd,
    Neither,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Monotonicity {
    Increasing,
    Decreasing,
    Constant,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MonotonicInterval {
    pub start: f64,
    pub end: f64,
    pub direction: Monotonicity,
}

/// Compact and detailed summary of the active expression inside the current viewport.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FunctionAnalysis {
    pub y_intercept: Option<f64>,
    pub zeros: Vec<f64>,
    pub undefined_count: usize,
    pub sample_count: usize,
    pub sampled_min: Option<f64>,
    pub sampled_max: Option<f64>,
    pub comparison: Option<CompareOp>,
    pub y_intercepts: Vec<f64>,
    pub domain: Vec<Interval>,
    pub range: Option<(f64, f64)>,
    pub minima: Vec<AnalysisPoint>,
    pub maxima: Vec<AnalysisPoint>,
    pub inflection_points: Vec<AnalysisPoint>,
    pub vertical_asymptotes: Vec<f64>,
    pub horizontal_asymptotes: Vec<f64>,
    pub oblique_asymptotes: Vec<ObliqueAsymptote>,
    pub parity: Parity,
    pub period: Option<f64>,
    pub monotonic: Vec<MonotonicInterval>,
    pub comparison_intervals: Vec<Interval>,
    pub implicit: bool,
    pub error: Option<String>,
}

impl FunctionAnalysis {
    pub fn is_comparison(&self) -> bool {
        self.comparison.is_some()
    }

    pub fn defined_count(&self) -> usize {
        self.sample_count.saturating_sub(self.undefined_count)
    }

    pub fn x_intercepts(&self) -> &[f64] {
        &self.zeros
    }
}

/// Analyzes the graph's active equation across `viewport`.
pub fn analyze_active(graph: &Graphing, viewport: Viewport) -> Option<FunctionAnalysis> {
    analyze(graph, graph.active_equation(), viewport)
}

/// Samples `index` across the viewport to report intercepts, domain, extrema,
/// inflection points, asymptotes, parity, period, monotonicity and inequalities.
/// Returns `None` when the equation index is out of range.
pub fn analyze(graph: &Graphing, index: usize, viewport: Viewport) -> Option<FunctionAnalysis> {
    if index >= graph.equation_count() {
        return None;
    }
    if graph.is_implicit(index) {
        return Some(implicit_analysis::analyze_implicit(graph, index, viewport));
    }
    let samples = sample_positions(viewport, ANALYSIS_SAMPLES);
    let values: Vec<Option<f64>> = samples
        .iter()
        .map(|&x| graph.evaluate_equation(index, x).ok())
        .collect();
    Some(analyze_values(graph, index, viewport, &samples, &values))
}

pub(super) use implicit_analysis::analyze_implicit;

pub(super) fn sample_positions(viewport: Viewport, sample_count: usize) -> Vec<f64> {
    let count = sample_count.max(2);
    (0..count)
        .map(|sample| viewport.x_from_fraction(sample as f64 / (count - 1) as f64))
        .collect()
}

/// Analyzes precomputed y values at `samples` so caches can reuse plot samples.
pub(super) fn analyze_values(
    graph: &Graphing,
    index: usize,
    viewport: Viewport,
    samples: &[f64],
    values: &[Option<f64>],
) -> FunctionAnalysis {
    let comparison = graph.comparison_op(index);
    let undefined_count = values.iter().filter(|value| value.is_none()).count();
    let mut sampled_min: Option<f64> = None;
    let mut sampled_max: Option<f64> = None;
    for value in values
        .iter()
        .flatten()
        .copied()
        .filter(|value| value.is_finite())
    {
        sampled_min = Some(sampled_min.map_or(value, |current| current.min(value)));
        sampled_max = Some(sampled_max.map_or(value, |current| current.max(value)));
    }
    let error = if undefined_count == samples.len() && !samples.is_empty() {
        graph
            .evaluate_equation(index, viewport.center())
            .err()
            .map(|error| error.message().to_string())
    } else {
        None
    };
    if let Some(op) = comparison {
        let comparison_intervals =
            super::shading::shade_bands(graph, index, viewport, ANALYSIS_SAMPLES)
                .into_iter()
                .filter_map(|band| {
                    let min = viewport.x_from_fraction(band.start);
                    let max = viewport.x_from_fraction(band.end);
                    (max > min).then_some(Interval::new(min, max))
                })
                .collect();
        let domain = domain_intervals(samples, values);
        return FunctionAnalysis {
            undefined_count,
            sample_count: samples.len(),
            sampled_min,
            sampled_max,
            comparison: Some(op),
            domain,
            range: sampled_range(sampled_min, sampled_max),
            comparison_intervals,
            error,
            ..FunctionAnalysis::default()
        };
    }
    let y_intercept = graph
        .evaluate_equation(index, 0.0)
        .ok()
        .filter(|value| value.is_finite());
    let zeros = search::find_zeros(graph, index, viewport, samples, values);
    let (minima, maxima) = search::find_extrema(graph, index, viewport, samples, values);
    let vertical_asymptotes =
        asymptotes::vertical_asymptotes(graph, index, viewport, samples, values);
    let mut inflection_points = search::find_inflections(graph, index, viewport, samples, values);
    let pole_tolerance = viewport.span() * 1e-3;
    inflection_points.retain(|point| {
        vertical_asymptotes
            .iter()
            .all(|pole| (point.x - pole).abs() > pole_tolerance)
    });
    let (horizontal_asymptotes, oblique_asymptotes) =
        asymptotes::horizontal_oblique_asymptotes(graph, index);
    let domain = domain_with_asymptotes(samples, values, &vertical_asymptotes);
    let parity = parity(graph, index);
    let period = period(graph, index, sampled_min, sampled_max);
    let monotonic = monotonic_intervals(graph, index, &domain, &minima, &maxima);
    FunctionAnalysis {
        y_intercept,
        zeros,
        undefined_count,
        sample_count: samples.len(),
        sampled_min,
        sampled_max,
        comparison: None,
        y_intercepts: y_intercept.into_iter().collect(),
        domain,
        range: sampled_range(sampled_min, sampled_max),
        minima,
        maxima,
        inflection_points,
        vertical_asymptotes,
        horizontal_asymptotes,
        oblique_asymptotes,
        parity,
        period,
        monotonic,
        comparison_intervals: Vec::new(),
        implicit: false,
        error,
    }
}

fn sampled_range(min: Option<f64>, max: Option<f64>) -> Option<(f64, f64)> {
    Some((min?, max?))
}

fn domain_intervals(samples: &[f64], values: &[Option<f64>]) -> Vec<Interval> {
    let mut intervals = Vec::new();
    let mut start: Option<f64> = None;
    let mut last = 0.0;
    for (&x, value) in samples.iter().zip(values.iter()) {
        let defined = value.is_some_and(f64::is_finite);
        match (defined, start) {
            (true, None) => {
                start = Some(x);
                last = x;
            }
            (true, Some(_)) => last = x,
            (false, Some(first)) => {
                intervals.push(Interval::new(first, last));
                start = None;
            }
            (false, None) => {}
        }
    }
    if let Some(first) = start {
        intervals.push(Interval::new(first, last));
    }
    intervals
}

fn domain_with_asymptotes(
    samples: &[f64],
    values: &[Option<f64>],
    verticals: &[f64],
) -> Vec<Interval> {
    let mut intervals = domain_intervals(samples, values);
    let step = samples
        .windows(2)
        .next()
        .map(|pair| (pair[1] - pair[0]).abs())
        .unwrap_or(0.0);
    for &asymptote in verticals {
        for interval in &mut intervals {
            let reach = (step * 3.0).max(1e-9);
            if interval.min > asymptote && interval.min - asymptote <= reach {
                interval.min = asymptote;
            }
            if interval.max < asymptote && asymptote - interval.max <= reach {
                interval.max = asymptote;
            }
        }
    }
    let mut snapped = Vec::with_capacity(intervals.len());
    for interval in intervals {
        let mut cuts: Vec<f64> = verticals
            .iter()
            .copied()
            .filter(|&a| a > interval.min + 1e-12 && a < interval.max - 1e-12)
            .collect();
        cuts.sort_by(f64::total_cmp);
        let mut start = interval.min;
        for cut in cuts {
            if cut > start + 1e-12 {
                snapped.push(Interval::new(start, cut));
            }
            start = cut;
        }
        if interval.max > start + 1e-12 {
            snapped.push(Interval::new(start, interval.max));
        }
    }
    snapped.truncate(MAX_INTERVALS);
    snapped
}

fn parity(graph: &Graphing, index: usize) -> Parity {
    let probes = [0.37, 0.83, 1.29, 1.71, 2.37, 3.19];
    let mut pairs = 0usize;
    let mut even = true;
    let mut odd = true;
    for x in probes {
        let (Ok(positive), Ok(negative)) = (
            graph.evaluate_equation(index, x),
            graph.evaluate_equation(index, -x),
        ) else {
            continue;
        };
        pairs += 1;
        let tolerance = 1e-6 * (1.0 + positive.abs().max(negative.abs()));
        if (positive - negative).abs() > tolerance {
            even = false;
        }
        if (positive + negative).abs() > tolerance {
            odd = false;
        }
    }
    if pairs < 2 {
        Parity::Unknown
    } else if even {
        Parity::Even
    } else if odd {
        Parity::Odd
    } else {
        Parity::Neither
    }
}

fn period(
    graph: &Graphing,
    index: usize,
    sampled_min: Option<f64>,
    sampled_max: Option<f64>,
) -> Option<f64> {
    let (Some(min), Some(max)) = (sampled_min, sampled_max) else {
        return None;
    };
    if (max - min).abs() < 1e-9 {
        return None;
    }
    let full_turn = match graph.angle_unit() {
        AngleUnit::Radians => std::f64::consts::TAU,
        AngleUnit::Degrees => 360.0,
        AngleUnit::Gradians => 400.0,
    };
    let probes = [0.127, 0.311, 0.523, 0.789, 1.113, -0.217];
    let mut candidates: Vec<f64> = (1..=8).rev().map(|k| full_turn / k as f64).collect();
    candidates.push(full_turn * 2.0);
    for candidate in candidates {
        let mut matched = 0usize;
        let mut failed = false;
        for fraction in probes {
            let x = fraction * full_turn;
            let (Ok(a), Ok(b)) = (
                graph.evaluate_equation(index, x),
                graph.evaluate_equation(index, x + candidate),
            ) else {
                continue;
            };
            let tolerance = 1e-5 * (1.0 + a.abs().max(b.abs()));
            if (a - b).abs() > tolerance {
                failed = true;
                break;
            }
            matched += 1;
        }
        if !failed && matched >= 4 {
            return Some(candidate);
        }
    }
    None
}

fn monotonic_intervals(
    graph: &Graphing,
    index: usize,
    domain: &[Interval],
    minima: &[AnalysisPoint],
    maxima: &[AnalysisPoint],
) -> Vec<MonotonicInterval> {
    let mut breaks: Vec<f64> = minima
        .iter()
        .chain(maxima.iter())
        .map(|point| point.x)
        .collect();
    breaks.sort_by(f64::total_cmp);
    let mut intervals = Vec::new();
    for span in domain {
        let mut edges = vec![span.min];
        for &point in &breaks {
            if point > span.min + 1e-9 && point < span.max - 1e-9 {
                edges.push(point);
            }
        }
        edges.push(span.max);
        edges.dedup_by(|a, b| (*a - *b).abs() <= 1e-9);
        for pair in edges.windows(2) {
            let (start, end) = (pair[0], pair[1]);
            if end - start <= 1e-9 {
                continue;
            }
            let direction = interval_direction(graph, index, start, end);
            if intervals.len() < MAX_INTERVALS {
                intervals.push(MonotonicInterval {
                    start,
                    end,
                    direction,
                });
            }
        }
    }
    intervals
}

fn interval_direction(graph: &Graphing, index: usize, start: f64, end: f64) -> Monotonicity {
    let inset = (end - start) * 0.01;
    let low_x = start + inset;
    let high_x = end - inset;
    let low = graph
        .evaluate_equation(index, low_x)
        .or_else(|_| graph.evaluate_equation(index, (low_x + high_x) * 0.5))
        .ok();
    let high = graph
        .evaluate_equation(index, high_x)
        .or_else(|_| graph.evaluate_equation(index, (low_x + high_x) * 0.5))
        .ok();
    match (low, high) {
        (Some(low), Some(high)) => {
            let tolerance = 1e-7 * (1.0 + low.abs().max(high.abs()));
            if high - low > tolerance {
                Monotonicity::Increasing
            } else if low - high > tolerance {
                Monotonicity::Decreasing
            } else {
                Monotonicity::Constant
            }
        }
        _ => Monotonicity::Constant,
    }
}
