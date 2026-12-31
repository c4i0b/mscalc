use super::*;

fn graph(expression: &str) -> Graphing {
    let mut graph = Graphing::new();
    graph.set_expression(expression).unwrap();
    graph
}

fn radians(expression: &str) -> Graphing {
    let mut graph = Graphing::new().with_angle_unit(AngleUnit::Radians);
    graph.set_expression(expression).unwrap();
    graph
}

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-3,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn quadratic_reports_intercept_zeros_and_sampled_extrema() {
    let analysis = analyze(&graph("x^2 - 4"), 0, Viewport::default()).unwrap();
    assert_eq!(analysis.y_intercept, Some(-4.0));
    assert_eq!(analysis.zeros.len(), 2);
    assert_close(analysis.zeros[0], -2.0);
    assert_close(analysis.zeros[1], 2.0);
    assert_eq!(analysis.undefined_count, 0);
    assert_eq!(analysis.sample_count, ANALYSIS_SAMPLES);
    assert_eq!(analysis.sampled_min, Some(-4.0));
    assert_eq!(analysis.sampled_max, Some(96.0));
    assert!(!analysis.is_comparison());
    assert_eq!(analysis.parity, Parity::Even);
}

#[test]
fn quadratic_reports_minimum_parity_and_monotonicity() {
    let analysis = analyze(&graph("x^2"), 0, Viewport::default()).unwrap();
    assert_eq!(analysis.zeros.len(), 1);
    assert_close(analysis.zeros[0], 0.0);
    assert_eq!(analysis.minima.len(), 1);
    assert_close(analysis.minima[0].x, 0.0);
    assert_close(analysis.minima[0].y, 0.0);
    assert!(analysis.maxima.is_empty());
    assert!(analysis.inflection_points.is_empty());
    assert_eq!(analysis.parity, Parity::Even);
    assert!(analysis.period.is_none());
    assert_eq!(analysis.monotonic.len(), 2);
    assert_eq!(analysis.monotonic[0].direction, Monotonicity::Decreasing);
    assert_eq!(analysis.monotonic[1].direction, Monotonicity::Increasing);
    assert_eq!(analysis.domain.len(), 1);
    assert_close(analysis.domain[0].min, -10.0);
    assert_close(analysis.domain[0].max, 10.0);
}

#[test]
fn shifted_even_multiplicity_root_is_found_and_refined() {
    let analysis = analyze(&graph("(x-0.123)^2"), 0, Viewport::default()).unwrap();
    assert_eq!(analysis.zeros.len(), 1);
    assert!((analysis.zeros[0] - 0.123).abs() < 1e-5);
    assert_eq!(analysis.minima.len(), 1);
    assert!((analysis.minima[0].x - 0.123).abs() < 1e-4);
    assert!(analysis.minima[0].y.abs() < 1e-8);
    let absolute = analyze(&graph("abs(x-0.123)"), 0, Viewport::default()).unwrap();
    assert_eq!(absolute.zeros.len(), 1);
    assert!((absolute.zeros[0] - 0.123).abs() < 1e-4);
}

#[test]
fn tangent_root_at_sample_is_found_once() {
    let analysis = analyze(&graph("x^2"), 0, Viewport::default()).unwrap();
    assert_eq!(analysis.zeros.len(), 1);
    assert_close(analysis.zeros[0], 0.0);
}

#[test]
fn sine_reports_period_parity_extrema_and_inflections() {
    let analysis = analyze(&radians("sin(x)"), 0, Viewport::default()).unwrap();
    assert_eq!(analysis.parity, Parity::Odd);
    assert_close(analysis.period.unwrap(), std::f64::consts::TAU);
    assert!(!analysis.maxima.is_empty());
    assert!(!analysis.minima.is_empty());
    assert!(!analysis.inflection_points.is_empty());
    assert!(
        analysis
            .inflection_points
            .iter()
            .any(|point| point.x.abs() < 0.05 && point.y.abs() < 0.05)
    );
    assert!(
        analysis
            .monotonic
            .iter()
            .any(|interval| interval.direction == Monotonicity::Increasing)
    );
    assert!(
        analysis
            .monotonic
            .iter()
            .any(|interval| interval.direction == Monotonicity::Decreasing)
    );
}

#[test]
fn sine_period_follows_angle_unit_and_frequency() {
    let degrees = analyze(&graph("sin(x)"), 0, Viewport::default()).unwrap();
    assert_close(degrees.period.unwrap(), 360.0);
    let doubled = analyze(&radians("sin(2x)"), 0, Viewport::default()).unwrap();
    assert_close(doubled.period.unwrap(), std::f64::consts::PI);
    let tangent = analyze(&radians("tan(x)"), 0, Viewport::default()).unwrap();
    assert_close(tangent.period.unwrap(), std::f64::consts::PI);
    let cosine = analyze(&radians("cos(x)"), 0, Viewport::default()).unwrap();
    assert_close(cosine.period.unwrap(), std::f64::consts::TAU);
}

#[test]
fn reciprocal_reports_domain_gap_asymptotes_and_parity() {
    let viewport = Viewport::from_range(-1.0, 1.0).unwrap();
    let analysis = analyze(&graph("1/x"), 0, viewport).unwrap();
    assert_eq!(analysis.undefined_count, 1);
    assert_eq!(analysis.defined_count(), ANALYSIS_SAMPLES - 1);
    assert!(analysis.zeros.is_empty());
    assert_eq!(analysis.y_intercept, None);
    assert_eq!(analysis.parity, Parity::Odd);
    assert_eq!(analysis.vertical_asymptotes.len(), 1);
    assert_close(analysis.vertical_asymptotes[0], 0.0);
    assert_eq!(analysis.horizontal_asymptotes.len(), 1);
    assert_close(analysis.horizontal_asymptotes[0], 0.0);
    assert!(analysis.oblique_asymptotes.is_empty());
    assert_eq!(analysis.domain.len(), 2);
    assert!(
        analysis
            .monotonic
            .iter()
            .all(|interval| interval.direction == Monotonicity::Decreasing)
    );
}

#[test]
fn rational_function_reports_oblique_and_vertical_asymptotes() {
    let analysis = analyze(
        &graph("(x^2+1)/x"),
        0,
        Viewport::from_range(-5.0, 5.0).unwrap(),
    )
    .unwrap();
    assert_eq!(analysis.vertical_asymptotes.len(), 1);
    assert_close(analysis.vertical_asymptotes[0], 0.0);
    assert_eq!(analysis.oblique_asymptotes.len(), 1);
    assert_close(analysis.oblique_asymptotes[0].slope, 1.0);
    assert!(analysis.oblique_asymptotes[0].intercept.abs() < 1e-2);
}

#[test]
fn absolute_value_reports_minimum_and_piecewise_monotonicity() {
    let analysis = analyze(&graph("abs(x)"), 0, Viewport::default()).unwrap();
    assert_eq!(analysis.parity, Parity::Even);
    assert_eq!(analysis.zeros.len(), 1);
    assert_close(analysis.zeros[0], 0.0);
    assert_eq!(analysis.minima.len(), 1);
    assert_close(analysis.minima[0].x, 0.0);
    assert!(analysis.maxima.is_empty());
    assert!(analysis.inflection_points.is_empty());
    assert_eq!(analysis.monotonic.len(), 2);
}

#[test]
fn cube_reports_odd_parity_and_inflection_point() {
    let analysis = analyze(&graph("x^3"), 0, Viewport::default()).unwrap();
    assert_eq!(analysis.parity, Parity::Odd);
    assert!(analysis.minima.is_empty());
    assert!(analysis.maxima.is_empty());
    assert_eq!(analysis.inflection_points.len(), 1);
    assert!(analysis.inflection_points[0].x.abs() < 0.05);
    assert!(analysis.inflection_points[0].y.abs() < 0.05);
}

#[test]
fn square_root_tracks_undefined_domain_and_boundary_zero() {
    let viewport = Viewport::from_range(-1.0, 1.0).unwrap();
    let analysis = analyze(&graph("sqrt(x)"), 0, viewport).unwrap();
    assert!(analysis.undefined_count > 100);
    assert_eq!(analysis.y_intercept, Some(0.0));
    assert_eq!(analysis.zeros.len(), 1);
    assert_close(analysis.zeros[0], 0.0);
    assert_eq!(analysis.sampled_min, Some(0.0));
    assert_eq!(analysis.sampled_max, Some(1.0));
    assert_close(analysis.domain[0].min, 0.0);
    assert_close(analysis.domain[0].max, 1.0);
}

#[test]
fn comparison_analysis_reports_operator_boolean_range_and_intervals() {
    let analysis = analyze(&graph("x >= 1"), 0, Viewport::default()).unwrap();
    assert_eq!(analysis.comparison, Some(CompareOp::Ge));
    assert!(analysis.is_comparison());
    assert_eq!(analysis.y_intercept, None);
    assert!(analysis.zeros.is_empty());
    assert_eq!(analysis.sampled_min, Some(0.0));
    assert_eq!(analysis.sampled_max, Some(1.0));
    assert_eq!(analysis.comparison_intervals.len(), 1);
    assert_close(analysis.comparison_intervals[0].min, 1.0);
    assert_close(analysis.comparison_intervals[0].max, 10.0);
    assert!(analyze(&graph("x"), 5, Viewport::default()).is_none());
}

#[test]
fn implicit_circle_reports_intercepts_extents_and_extrema() {
    let mut graph = Graphing::new();
    graph.set_expression("x^2 + y^2 = 1").unwrap();
    let viewport = Viewport::from_ranges(-2.0, 2.0, -2.0, 2.0).unwrap();
    let analysis = analyze(&graph, 0, viewport).unwrap();
    assert!(analysis.implicit);
    assert_eq!(analysis.zeros.len(), 2);
    assert_close(analysis.zeros[0], -1.0);
    assert_close(analysis.zeros[1], 1.0);
    assert_eq!(analysis.y_intercepts.len(), 2);
    assert_close(analysis.y_intercepts[0], -1.0);
    assert_close(analysis.y_intercepts[1], 1.0);
    let (min_x, max_x) = (analysis.domain[0].min, analysis.domain[0].max);
    assert!((min_x + 1.0).abs() < 0.1 && (max_x - 1.0).abs() < 0.1);
    let (min_y, max_y) = analysis.range.unwrap();
    assert!((min_y + 1.0).abs() < 0.1 && (max_y - 1.0).abs() < 0.1);
    assert_eq!(analysis.minima.len(), 1);
    assert!(analysis.minima[0].y < -0.9);
    assert_eq!(analysis.maxima.len(), 1);
    assert!(analysis.maxima[0].y > 0.9);
    assert_eq!(analysis.monotonic.len(), 0);
    assert!(analysis.error.is_none());
}

#[test]
fn empty_expression_reports_error_message() {
    let analysis = analyze(&Graphing::new(), 0, Viewport::default()).unwrap();
    assert_eq!(analysis.undefined_count, ANALYSIS_SAMPLES);
    assert!(
        analysis
            .error
            .as_deref()
            .is_some_and(|error| error.contains("empty"))
    );
}
