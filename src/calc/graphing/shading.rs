use super::scene::Rgb;
use super::{Graphing, Viewport};

/// Default number of samples used to discover inequality shading transitions.
pub const SHADE_SAMPLES: usize = 321;
const MAX_BANDS: usize = 64;
const REFINE_STEPS: u32 = 24;

/// Horizontal interval in normalized viewport fractions where a comparison is true.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadeBand {
    pub start: f64,
    pub end: f64,
}

impl ShadeBand {
    pub fn width(&self) -> f64 {
        self.end - self.start
    }
}

/// Samples a comparison expression across the viewport and returns the contiguous
/// normalized x intervals where it evaluates to true. Undefined points count as false.
pub fn shade_bands(
    graph: &Graphing,
    index: usize,
    viewport: Viewport,
    samples: usize,
) -> Vec<ShadeBand> {
    if graph.comparison_op(index).is_none() {
        return Vec::new();
    }
    let samples = samples.max(2);
    let xs: Vec<f64> = (0..samples)
        .map(|sample| {
            let fraction = sample as f64 / (samples - 1) as f64;
            viewport.x_from_fraction(fraction)
        })
        .collect();
    let truth: Vec<bool> = xs
        .iter()
        .map(|&x| comparison_truth(graph, index, x))
        .collect();
    let mut bands = Vec::new();
    let mut cursor = 0usize;
    while cursor < samples {
        if !truth[cursor] {
            cursor += 1;
            continue;
        }
        let run_start = cursor;
        while cursor + 1 < samples && truth[cursor + 1] {
            cursor += 1;
        }
        let run_end = cursor;
        let start = if run_start == 0 {
            0.0
        } else {
            let boundary = refine_transition(graph, index, xs[run_start - 1], xs[run_start], false);
            viewport.x_to_fraction(boundary)
        };
        let end = if run_end + 1 >= samples {
            1.0
        } else {
            let boundary = refine_transition(graph, index, xs[run_end], xs[run_end + 1], true);
            viewport.x_to_fraction(boundary)
        };
        push_band(&mut bands, start.clamp(0.0, 1.0), end.clamp(0.0, 1.0));
        if bands.len() >= MAX_BANDS {
            break;
        }
        cursor += 1;
    }
    bands
}

fn comparison_truth(graph: &Graphing, index: usize, x: f64) -> bool {
    graph.evaluate_comparison(index, x).unwrap_or(false)
}

fn refine_transition(
    graph: &Graphing,
    index: usize,
    left: f64,
    right: f64,
    left_truth: bool,
) -> f64 {
    let mut low = left;
    let mut high = right;
    for _ in 0..REFINE_STEPS {
        let mid = (low + high) * 0.5;
        if comparison_truth(graph, index, mid) == left_truth {
            low = mid;
        } else {
            high = mid;
        }
    }
    (low + high) * 0.5
}

fn push_band(bands: &mut Vec<ShadeBand>, start: f64, end: f64) {
    if end - start <= 1e-6 {
        return;
    }
    if let Some(last) = bands.last_mut()
        && start - last.end <= 1e-6
    {
        last.end = last.end.max(end);
        return;
    }
    bands.push(ShadeBand { start, end });
}

/// Blends a curve color towards the plot background for a light shading fill.
pub fn blend_shade(color: Rgb, background: Rgb, strength: f32) -> Rgb {
    let strength = strength.clamp(0.0, 1.0);
    let mix = |foreground: u8, backdrop: u8| {
        (foreground as f32 * strength + backdrop as f32 * (1.0 - strength)).round() as u8
    };
    Rgb(
        mix(color.0, background.0),
        mix(color.1, background.1),
        mix(color.2, background.2),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::Graphing;

    fn graph(expression: &str) -> Graphing {
        let mut graph = Graphing::new();
        graph.set_expression(expression).unwrap();
        graph
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 2e-3,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn inequality_bands_cover_truth_region_for_all_operators() {
        let viewport = Viewport::default();
        let right = shade_bands(&graph("x >= 1"), 0, viewport, SHADE_SAMPLES);
        assert_eq!(right.len(), 1);
        assert_close(right[0].start, 0.55);
        assert_eq!(right[0].end, 1.0);

        let strict = shade_bands(&graph("x > 1"), 0, viewport, SHADE_SAMPLES);
        assert_eq!(strict.len(), 1);
        assert_close(strict[0].start, 0.55);
        assert_eq!(strict[0].end, 1.0);

        let left = shade_bands(&graph("x <= -2"), 0, viewport, SHADE_SAMPLES);
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].start, 0.0);
        assert_close(left[0].end, 0.4);

        let strict_left = shade_bands(&graph("x < -2"), 0, viewport, SHADE_SAMPLES);
        assert_eq!(strict_left.len(), 1);
        assert_eq!(strict_left[0].start, 0.0);
        assert_close(strict_left[0].end, 0.4);
    }

    #[test]
    fn multiple_bands_handle_quadratic_and_constant_comparisons() {
        let viewport = Viewport::default();
        let bands = shade_bands(&graph("x^2 >= 1"), 0, viewport, SHADE_SAMPLES);
        assert_eq!(bands.len(), 2);
        assert_eq!(bands[0].start, 0.0);
        assert_close(bands[0].end, 0.45);
        assert_close(bands[1].start, 0.55);
        assert_eq!(bands[1].end, 1.0);

        let always = shade_bands(&graph("x >= x"), 0, viewport, SHADE_SAMPLES);
        assert_eq!(
            always,
            vec![ShadeBand {
                start: 0.0,
                end: 1.0
            }]
        );
        assert!(shade_bands(&graph("x > x"), 0, viewport, SHADE_SAMPLES).is_empty());
        assert!(shade_bands(&graph("x^2"), 0, viewport, SHADE_SAMPLES).is_empty());
    }

    #[test]
    fn undefined_regions_are_not_shaded() {
        let viewport = Viewport::from_range(-1.0, 1.0).unwrap();
        let bands = shade_bands(&graph("sqrt(x) >= 0"), 0, viewport, SHADE_SAMPLES);
        assert_eq!(bands.len(), 1);
        assert_close(bands[0].start, 0.5);
        assert_eq!(bands[0].end, 1.0);
    }

    #[test]
    fn shade_color_blends_toward_background() {
        let light = blend_shade(Rgb(0, 0, 0), Rgb(255, 255, 255), 0.2);
        assert_eq!(light, Rgb(204, 204, 204));
        let dark = blend_shade(Rgb(255, 255, 255), Rgb(32, 32, 32), 0.2);
        assert_eq!(dark, Rgb(77, 77, 77));
    }
}
