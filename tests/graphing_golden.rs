use mscalc::calc::graphing::{
    GraphKeyAction, TraceCursor, TraceResult, Viewport, auto_y_range, axis_ticks, clip_segment,
    edited_range, format_coordinate, format_row, nice_step, scroll_zoom_factor, table_rows,
    trace_at,
};
use mscalc::calc::{AngleUnit, GraphError, Graphing};
use mscalc::ui::view::GraphingUi;
use std::f64::consts::{E, PI};
fn graph(expression: &str) -> Graphing {
    let mut graphing = Graphing::new().with_angle_unit(AngleUnit::Radians);
    graphing.set_expression(expression).unwrap();
    graphing
}
fn eval(expression: &str, x: f64) -> f64 {
    graph(expression).evaluate(x).unwrap()
}
fn error(expression: &str, x: f64) -> GraphError {
    graph(expression).evaluate(x).unwrap_err()
}
fn assert_close(actual: f64, expected: f64) {
    let tolerance = 1e-9 * expected.abs().max(1.0);
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected}, got {actual}"
    );
}
fn parse_error(expression: &str) -> GraphError {
    let mut graphing = Graphing::new();
    graphing.set_expression(expression).unwrap_err()
}
#[test]
fn new_graph_seeds_an_empty_editable_row() {
    let graphing = Graphing::new();
    assert_eq!(graphing.equation_count(), 1);
    assert_eq!(graphing.expression(), "");
    assert!(graphing.is_empty_equation(0));
    assert_eq!(Graphing::default(), graphing);
    let mut graphing = graphing;
    graphing.set_expression("x^2").unwrap();
    assert_eq!(graphing.evaluate(3.0), Ok(9.0));
}
#[test]
fn set_expression_changes_graph_and_keeps_previous_on_error() {
    let mut graphing = Graphing::new();
    graphing.set_expression("2x+1").unwrap();
    assert_eq!(graphing.expression(), "2x+1");
    assert_eq!(graphing.evaluate(4.0), Ok(9.0));
    let err = graphing.set_expression("2+").unwrap_err();
    assert!(matches!(err, GraphError::Parse(_)));
    assert!(!err.message().is_empty());
    assert_eq!(graphing.expression(), "2x+1");
    assert_eq!(graphing.evaluate(4.0), Ok(9.0));
    graphing.set_expression("x^3").unwrap();
    assert_eq!(graphing.expression(), "x^3");
    assert_eq!(graphing.evaluate(2.0), Ok(8.0));
}
#[test]
fn polynomials_and_arithmetic() {
    assert_eq!(eval("x^2 + 2*x + 1", 3.0), 16.0);
    assert_eq!(eval("3x^2 - 2x + 1", 2.0), 9.0);
    assert_eq!(eval("x / 2 + 0.5", 3.0), 2.0);
    assert_close(eval("x^0.5", 9.0), 3.0);
}
#[test]
fn precedence_and_associativity() {
    assert_eq!(eval("2+3*4", 0.0), 14.0);
    assert_eq!(eval("2*3+4", 0.0), 10.0);
    assert_eq!(eval("2-3-4", 0.0), -5.0);
    assert_eq!(eval("8/4/2", 0.0), 1.0);
    assert_eq!(eval("2*3^2", 0.0), 18.0);
    assert_eq!(eval("2^3^2", 0.0), 512.0);
    assert_eq!(eval("-2^2", 0.0), -4.0);
    assert_eq!(eval("(-2)^2", 0.0), 4.0);
    assert_eq!(eval("2^-2", 0.0), 0.25);
}
#[test]
fn unary_and_parentheses() {
    assert_eq!(eval("-(-3)", 0.0), 3.0);
    assert_eq!(eval("+5", 0.0), 5.0);
    assert_eq!(eval("--x", 2.0), 2.0);
    assert_eq!(eval("-(x+1)", 2.0), -3.0);
    assert_eq!(eval("(2+3)*4", 0.0), 20.0);
    assert_eq!(eval("2*(3+(4-1))", 0.0), 12.0);
}
#[test]
fn functions_and_constants() {
    assert_close(eval("sin(pi/2)", 0.0), 1.0);
    assert_close(eval("cos(0)", 0.0), 1.0);
    assert_close(eval("tan(0)", 0.0), 0.0);
    assert_close(eval("sqrt(9)", 0.0), 3.0);
    assert_close(eval("abs(-4)", 0.0), 4.0);
    assert_close(eval("ln(e)", 0.0), 1.0);
    assert_close(eval("log(1000)", 0.0), 3.0);
    assert_close(eval("exp(1)", 0.0), E);
    assert_close(eval("sqrt(abs(-16))", 0.0), 4.0);
    assert_close(eval("min(3, 5)", 0.0), 3.0);
    assert_close(eval("max(-1, -5)", 0.0), -1.0);
    assert_close(eval("min(max(1, 2), 0)", 0.0), 0.0);
    assert_close(eval("pi", 0.0), PI);
    assert_close(eval("e", 0.0), E);
    assert_close(eval("2pi", 0.0), 2.0 * PI);
    assert_close(eval("e^2", 0.0), E * E);
}
#[test]
fn implicit_multiplication() {
    assert_eq!(eval("2x", 3.0), 6.0);
    assert_eq!(eval("2(x+1)", 2.0), 6.0);
    assert_eq!(eval("x(x-1)", 4.0), 12.0);
    assert_eq!(eval("(x+1)(x-1)", 3.0), 8.0);
    assert_eq!(eval("2x^2", 3.0), 18.0);
    assert_close(eval("x sin(x)", 1.0), 1.0_f64.sin());
    assert_close(eval("sin(x)cos(x)", 1.0), 1.0_f64.sin() * 1.0_f64.cos());
}
#[test]
fn numeric_literals_and_scientific_notation() {
    assert_eq!(eval("1e3", 0.0), 1000.0);
    assert_eq!(eval("2E3", 0.0), 2000.0);
    assert_eq!(eval("1.5e-2", 0.0), 0.015);
    assert_eq!(eval(".5x", 4.0), 2.0);
    assert_close(eval("2e", 0.0), 2.0 * E);
}
#[test]
fn domain_errors_per_evaluation() {
    let sqrt = error("sqrt(x)", -1.0);
    assert!(matches!(sqrt, GraphError::Domain(_)));
    assert!(sqrt.message().contains("square root"));
    assert!(matches!(error("ln(x)", 0.0), GraphError::Domain(_)));
    assert!(matches!(error("ln(x)", -1.0), GraphError::Domain(_)));
    assert!(matches!(error("log(x)", 0.0), GraphError::Domain(_)));
    assert!(matches!(error("log(x)", -1.0), GraphError::Domain(_)));
    assert!(matches!(error("(-1)^x", 0.5), GraphError::Domain(_)));
    assert_eq!(error("1/x", 0.0), GraphError::DivisionByZero);
    assert_eq!(error("1/(x-1)", 1.0), GraphError::DivisionByZero);
    assert_eq!(error("0/0", 0.0), GraphError::DivisionByZero);
    assert_eq!(error("exp(1000)", 0.0), GraphError::NonFinite);
    assert_eq!(error("x", f64::NAN), GraphError::NonFinite);
    let display = GraphError::DivisionByZero;
    assert_eq!(display.to_string(), display.message());
    assert_eq!(display.to_string(), "division by zero");
}
#[test]
fn malformed_expressions_are_rejected_with_messages() {
    let cases = [
        ("2+", "expected a value"),
        ("(2+3", "closing parenthesis"),
        ("2+3)", "end of expression"),
        ("2 * * 3", "expected a value"),
        ("foo(x)", "unknown identifier"),
        ("sin", "must be followed by '('"),
        ("sin(1,2)", "expects 1 argument"),
        ("min(1)", "expects 2 argument"),
        ("sin(1", "missing ')'"),
        ("2 @ 3", "unexpected character"),
        (".", "invalid number"),
        ("1e999", "out of range"),
        ("min(1,)", "expected a value"),
    ];
    for (expression, expected_fragment) in cases {
        let err = parse_error(expression);
        assert!(
            matches!(err, GraphError::Parse(_)),
            "expected parse error for {expression:?}, got {err:?}"
        );
        assert!(
            err.message().contains(expected_fragment),
            "message for {expression:?} was {:?}",
            err.message()
        );
        assert_eq!(err.to_string(), err.message());
    }
    let mut graph = Graphing::new();
    graph.set_expression("x").unwrap();
    graph.set_expression("   ").unwrap();
    assert_eq!(graph.expression(), "");
    assert!(graph.is_empty_equation(0));
    assert!(matches!(graph.evaluate(0.0), Err(GraphError::Parse(_))));
}
#[test]
fn sample_includes_endpoints_evenly_spaced() {
    let graphing = graph("x^2");
    let points = graphing.sample(-2.0, 2.0, 5);
    assert_eq!(points.len(), 5);
    let expected = [(-2.0, 4.0), (-1.0, 1.0), (0.0, 0.0), (1.0, 1.0), (2.0, 4.0)];
    for (point, (x, y)) in points.iter().zip(expected) {
        let (actual_x, actual_y) = point.unwrap();
        assert_eq!(actual_x, x);
        assert_eq!(actual_y, y);
    }
    assert!(graphing.sample(-1.0, 1.0, 0).is_empty());
    let single = graphing.sample(2.0, 4.0, 1);
    assert_eq!(single, vec![Some((2.0, 4.0))]);
}
#[test]
fn sample_marks_undefined_points_as_none() {
    let reciprocal = graph("1/x").sample(-1.0, 1.0, 3);
    assert_eq!(reciprocal[0], Some((-1.0, -1.0)));
    assert_eq!(reciprocal[1], None);
    assert_eq!(reciprocal[2], Some((1.0, 1.0)));
    let root = graph("sqrt(x)").sample(-1.0, 1.0, 3);
    assert_eq!(root, vec![None, Some((0.0, 0.0)), Some((1.0, 1.0))]);
}
#[test]
fn sample_follows_expression_changes() {
    let mut graphing = Graphing::new();
    graphing.set_expression("x^2").unwrap();
    assert_eq!(graphing.sample(0.0, 2.0, 3)[2], Some((2.0, 4.0)));
    graphing.set_expression("2x").unwrap();
    assert_eq!(graphing.sample(0.0, 2.0, 3)[2], Some((2.0, 4.0)));
    graphing.set_expression("x+1").unwrap();
    assert_eq!(
        graphing.sample(0.0, 2.0, 3),
        vec![Some((0.0, 1.0)), Some((1.0, 2.0)), Some((2.0, 3.0))]
    );
}
#[test]
fn viewport_defaults_to_minus_ten_to_ten_and_maps_x() {
    let viewport = Viewport::default();
    assert_eq!(viewport.x_min(), -10.0);
    assert_eq!(viewport.x_max(), 10.0);
    assert_eq!(viewport.span(), 20.0);
    assert_eq!(viewport.center(), 0.0);
    assert!(viewport.contains_x(0.0));
    assert!(!viewport.contains_x(11.0));
    assert_eq!(viewport.x_to_fraction(-10.0), 0.0);
    assert_eq!(viewport.x_to_fraction(10.0), 1.0);
    assert_eq!(viewport.x_to_fraction(0.0), 0.5);
    assert_eq!(viewport.x_from_fraction(0.25), -5.0);
}
#[test]
fn viewport_rejects_degenerate_ranges() {
    assert!(Viewport::from_range(1.0, 1.0).is_none());
    assert!(Viewport::from_range(2.0, 1.0).is_none());
    assert!(Viewport::from_range(f64::NAN, 1.0).is_none());
    assert!(Viewport::from_range(0.0, f64::INFINITY).is_none());
    assert!(Viewport::from_range(-1e12, 1e12).is_none());
    let viewport = Viewport::from_range(-2.0, 4.0).unwrap();
    assert_eq!(viewport.x_min(), -2.0);
    assert_eq!(viewport.x_max(), 4.0);
}
#[test]
fn viewport_zoom_in_out_and_anchor() {
    let mut viewport = Viewport::default();
    viewport.zoom_in();
    assert_close(viewport.x_min(), -8.0);
    assert_close(viewport.x_max(), 8.0);
    viewport.zoom_out();
    assert_close(viewport.x_min(), -10.0);
    assert_close(viewport.x_max(), 10.0);
    viewport.zoom(0.5, 10.0);
    assert_close(viewport.x_min(), 0.0);
    assert_close(viewport.x_max(), 10.0);
    let mut clamped = Viewport::default();
    for _ in 0..200 {
        clamped.zoom_in();
    }
    assert!(clamped.span().is_finite());
    assert!(clamped.span() >= 1e-6);
    assert_close(clamped.span(), 1e-6);
    clamped.zoom(0.0, 0.0);
    assert_close(clamped.span(), 1e-6);
}
#[test]
fn viewport_pan_left_right_and_reset() {
    let mut viewport = Viewport::default();
    viewport.pan_right();
    assert_close(viewport.x_min(), -8.0);
    assert_close(viewport.x_max(), 12.0);
    viewport.pan_left();
    assert_close(viewport.x_min(), -10.0);
    assert_close(viewport.x_max(), 10.0);
    viewport.pan_left();
    assert_close(viewport.x_min(), -12.0);
    assert_close(viewport.x_max(), 8.0);
    viewport.reset();
    assert_eq!(viewport, Viewport::default());
}
#[test]
fn tick_steps_and_axis_ticks_are_readable() {
    assert_eq!(nice_step(20.0, 5), 5.0);
    assert_eq!(nice_step(0.0, 5), 0.0);
    assert_eq!(nice_step(-1.0, 5), 0.0);
    assert_eq!(nice_step(20.0, 0), 0.0);
    assert_eq!(
        axis_ticks(-10.0, 10.0, 5),
        vec![-10.0, -5.0, 0.0, 5.0, 10.0]
    );
    assert!(axis_ticks(1.0, 1.0, 5).is_empty());
    let ticks = axis_ticks(0.0, 1.0, 4);
    assert!(!ticks.is_empty());
    assert!(ticks.iter().all(|tick| (0.0..=1.0).contains(tick)));
}
#[test]
fn auto_y_range_handles_empty_constant_and_outliers() {
    assert!(auto_y_range(&[]).is_none());
    assert!(auto_y_range(&[None, None]).is_none());
    let points = graph("x^2").sample(-2.0, 2.0, 81);
    let (low, high) = auto_y_range(&points).unwrap();
    assert!(low < 0.0);
    assert!(high > 4.0);
    assert!(high < 10.0);
    let constant = vec![Some((-1.0, 3.0)), Some((0.0, 3.0)), Some((1.0, 3.0))];
    let (low, high) = auto_y_range(&constant).unwrap();
    assert!(low < 3.0 && high > 3.0);
    assert!(high - low > 1.0);
    let outliers = vec![
        Some((-1.0, -2.0)),
        Some((-0.8, -1.5)),
        Some((-0.6, -1.0)),
        Some((-0.4, -0.5)),
        Some((0.0, 0.0)),
        Some((0.2, 0.5)),
        Some((0.4, 1.0)),
        Some((0.6, 1.5)),
        Some((0.8, 2.0)),
        Some((1.0, 1.0e9)),
    ];
    let (low, high) = auto_y_range(&outliers).unwrap();
    assert!(low > -5.0);
    assert!(low <= -2.0);
    assert!(high >= 2.0);
    assert!(high < 100.0);
    let asymptote = graph("1/x").sample(-1.0, 1.0, 81);
    let (low, high) = auto_y_range(&asymptote).unwrap();
    assert!(low > -10.0 && high < 10.0);
}
#[test]
fn clip_segment_trims_to_the_plot_box() {
    assert_eq!(
        clip_segment((-1.0, 0.5), (2.0, 0.5)),
        Some(((0.0, 0.5), (1.0, 0.5)))
    );
    assert_eq!(clip_segment((1.1, 0.2), (2.0, 0.8)), None);
    assert!(clip_segment((f64::NAN, 0.5), (0.5, 0.5)).is_none());
    let ((x0, y0), (x1, y1)) = clip_segment((0.2, 0.2), (1.5, 0.2)).unwrap();
    assert_close(x0, 0.2);
    assert_close(y0, 0.2);
    assert_close(x1, 1.0);
    assert_close(y1, 0.2);
}
#[test]
fn trace_maps_cursor_to_coordinates_and_undefined_errors() {
    let quadratic = graph("x^2");
    let viewport = Viewport::default();
    let center = trace_at(&quadratic, &viewport, 0.5);
    assert_eq!(
        center,
        TraceResult::Point {
            x: 0.0,
            y: 0.0,
            curve: None
        }
    );
    assert_eq!(center.label(), "x = 0, y = 0");
    assert_eq!(center.x(), 0.0);
    assert_eq!(center.y(), Some(0.0));
    let right = trace_at(&quadratic, &viewport, 0.75);
    assert_close(right.x(), 5.0);
    assert_close(right.y().unwrap(), 25.0);
    assert_eq!(right.label(), "x = 5, y = 25");
    let clamped = trace_at(&quadratic, &viewport, 2.0);
    assert_close(clamped.x(), 10.0);
    assert_close(clamped.y().unwrap(), 100.0);
    let domain = trace_at(
        &graph("sqrt(x)"),
        &Viewport::from_range(-1.0, 1.0).unwrap(),
        0.0,
    );
    assert!(matches!(domain, TraceResult::Undefined { .. }));
    assert!(domain.y().is_none());
    assert!(domain.label().contains("undefined"));
    assert!(domain.label().contains("square root"));
    let reciprocal = trace_at(&graph("1/x"), &viewport, 0.5);
    assert!(matches!(reciprocal, TraceResult::Undefined { .. }));
    assert!(reciprocal.label().contains("division by zero"));
}
#[test]
fn coordinate_formatting_is_compact_and_stable() {
    assert_eq!(format_coordinate(1.5), "1.5");
    assert_eq!(format_coordinate(-0.0), "0");
    assert_eq!(format_coordinate(1.23456), "1.2346");
    assert!(format_coordinate(1.0e7).contains('e'));
    assert_eq!(format_coordinate(f64::NAN), "undefined");
}
#[test]
fn invalid_input_sets_ui_error_and_preserves_previous_curve_until_fixed() {
    let mut graph = Graphing::new();
    let mut state = GraphingUi::new(&graph);
    assert_eq!(state.viewport, Viewport::default());
    state.input = "2x+1".to_string();
    state.apply_input(&mut graph);
    assert!(state.error.is_none());
    assert_eq!(graph.expression(), "2x+1");
    state.viewport.zoom_in();
    let zoomed = state.viewport;
    state.input = "2+".to_string();
    state.apply_input(&mut graph);
    assert!(
        state
            .error
            .as_deref()
            .is_some_and(|error| error.contains("expected a value"))
    );
    assert_eq!(graph.expression(), "2x+1");
    assert_eq!(graph.evaluate(4.0), Ok(9.0));
    assert_eq!(state.viewport, zoomed);
    state.input = "x^3".to_string();
    state.apply_input(&mut graph);
    assert!(state.error.is_none());
    assert_eq!(graph.expression(), "x^3");
    assert_eq!(graph.evaluate(2.0), Ok(8.0));
    state.viewport.reset();
    state.sync(&graph);
    assert_eq!(state.input, "x^3");
    assert!(state.error.is_none());
    assert_eq!(state.viewport, Viewport::default());
}
#[test]
fn interaction_helpers_cover_drag_scroll_range_trace_and_table() {
    let mut viewport = Viewport::default();
    viewport.pan_pixels(100.0, 200.0);
    assert_close(viewport.x_min(), -20.0);
    assert_close(viewport.x_max(), 0.0);
    viewport.zoom_at_fraction(0.5, 0.0);
    assert_close(viewport.x_min(), -20.0);
    assert_close(viewport.x_max(), -10.0);
    assert!(scroll_zoom_factor(60.0).unwrap() < 1.0);
    assert!(scroll_zoom_factor(-60.0).unwrap() > 1.0);
    assert!(scroll_zoom_factor(0.0).is_none());
    assert!(edited_range("-2", "4").unwrap().span() == 6.0);
    assert!(edited_range("4", "4").is_err());
    assert!(edited_range("", "4").is_err());
    assert!(edited_range("abc", "4").is_err());
    let mut cursor = TraceCursor::at_fraction(0.5);
    cursor.nudge(1);
    assert_close(cursor.fraction(), 0.52);
    cursor.nudge(-100);
    assert_eq!(cursor.fraction(), 0.0);
    let quadratic = graph("x^2");
    let rows = table_rows(&quadratic, -1.0, 1.0, 3);
    assert_eq!(rows.len(), 3);
    assert_eq!(format_row(&rows[1]), ("0".to_string(), "0".to_string()));
    let undefined = table_rows(&graph("1/x"), -1.0, 1.0, 3);
    assert_eq!(format_row(&undefined[1]).1, "undefined");
}
#[test]
fn ui_keypad_and_equation_list_edit_the_core() {
    let mut graph = Graphing::new();
    let mut ui = GraphingUi::new(&graph);
    ui.apply_key(&mut graph, GraphKeyAction::Clear);
    for token in ["2", "x", "+", "1"] {
        ui.apply_key(&mut graph, GraphKeyAction::Insert(token));
    }
    assert_eq!(ui.input, "2x+1");
    assert_eq!(graph.expression(), "2x+1");
    assert_eq!(graph.evaluate(3.0), Ok(7.0));
    ui.apply_key(&mut graph, GraphKeyAction::Backspace);
    assert_eq!(ui.input, "2x+");
    assert!(ui.error.is_some());
    assert_eq!(graph.expression(), "2x+1");
    ui.add_equation(&mut graph);
    assert_eq!(graph.equation_count(), 2);
    assert_eq!(graph.active_equation(), 1);
    assert_eq!(ui.input, "");
    ui.select_equation(&mut graph, 0);
    assert_eq!(graph.active_equation(), 0);
    assert_eq!(ui.input, "2x+");
    assert!(ui.error.is_some());
    ui.select_equation(&mut graph, 1);
    assert_eq!(ui.input, "");
    assert!(ui.error.is_none());
    ui.edit_row(&mut graph, 1, "x^2");
    assert_eq!(graph.equation(1), Some("x^2"));
    assert_eq!(ui.row_errors()[1], None);
    ui.edit_row(&mut graph, 1, "x^");
    assert!(ui.row_errors()[1].is_some());
    assert!(ui.focus_row(&mut graph, 1));
    assert_eq!(ui.input, "x^");
    ui.edit_row(&mut graph, 1, "x^2");
    ui.remove_equation(&mut graph, 0);
    assert_eq!(graph.equation_count(), 1);
    assert_eq!(graph.expression(), "x^2");
    ui.remove_equation(&mut graph, 0);
    assert_eq!(graph.equation_count(), 1);
    ui.sync(&graph);
    assert_eq!(ui.input, "x^2");
    assert!(ui.error.is_none());
}
