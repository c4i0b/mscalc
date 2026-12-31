use super::*;

fn graph(expression: &str) -> Graphing {
    let mut graph = Graphing::new();
    graph.set_expression(expression).unwrap();
    graph
}

#[test]
fn new_graph_starts_with_one_empty_row() {
    let graph = Graphing::new();
    assert_eq!(graph.equation_count(), 1);
    assert_eq!(graph.expression(), "");
    assert!(graph.is_empty_equation(0));
    assert_eq!(
        graph.evaluate(0.0),
        Err(GraphError::Parse("expression is empty".into()))
    );
    assert!(graph.can_add_equation());
}

#[test]
fn multiple_equations_add_select_edit_and_remove() {
    let mut graph = Graphing::new();
    graph.set_expression("x^2").unwrap();
    assert_eq!(graph.equation_count(), 1);
    assert_eq!(graph.equation(0), Some("x^2"));
    let added = graph.add_equation("2x + 1").unwrap();
    assert_eq!(added, 1);
    assert_eq!(graph.equation_count(), 2);
    assert_eq!(graph.active_equation(), 1);
    assert_eq!(graph.expression(), "2x + 1");
    assert_eq!(graph.evaluate(3.0), Ok(7.0));
    assert_eq!(graph.evaluate_equation(0, 3.0), Ok(9.0));
    assert_eq!(graph.sample_all(0.0, 2.0, 3).len(), 2);

    assert!(graph.set_active_equation(0));
    assert!(!graph.set_active_equation(9));
    assert_eq!(graph.active_equation(), 0);
    assert_eq!(graph.evaluate(4.0), Ok(16.0));

    let err = graph.set_equation(1, "2+").unwrap_err();
    assert!(matches!(err, GraphError::Parse(_)));
    assert_eq!(graph.equation(1), Some("2x + 1"));
    graph.set_equation(1, "x^3").unwrap();
    assert_eq!(graph.equation(1), Some("x^3"));
    assert_eq!(graph.evaluate_equation(1, 2.0), Ok(8.0));
    assert!(graph.add_equation("(").is_err());
    assert_eq!(graph.equation_count(), 2);

    assert!(graph.remove_equation(1));
    assert_eq!(graph.equation_count(), 1);
    assert_eq!(graph.equation(0), Some("x^2"));
    assert!(!graph.remove_equation(0));
    assert!(!graph.remove_equation(7));
    assert_eq!(graph.equation_count(), 1);
}

#[test]
fn empty_rows_can_be_added_cleared_and_capped_at_fourteen() {
    let mut graph = Graphing::new();
    assert_eq!(graph.add_equation(""), Ok(1));
    assert_eq!(graph.equation_count(), 2);
    assert!(graph.is_empty_equation(1));
    graph.set_equation(0, "x").unwrap();
    graph.set_equation(0, "   ").unwrap();
    assert_eq!(graph.equation(0), Some(""));
    assert!(graph.is_empty_equation(0));

    for index in 2..MAX_EQUATIONS {
        assert_eq!(graph.add_equation("x").unwrap(), index);
    }
    assert_eq!(graph.equation_count(), MAX_EQUATIONS);
    assert!(!graph.can_add_equation());
    let error = graph.add_equation("x").unwrap_err();
    assert!(matches!(error, GraphError::Limit(_)));
    assert!(error.message().contains("14"));
}

#[test]
fn colors_and_visibility_are_per_row() {
    let mut graph = Graphing::new();
    graph.add_equation("2x").unwrap();
    assert_eq!(graph.equation_color(0), Some(0));
    assert_eq!(graph.equation_color(1), Some(1));
    assert_eq!(graph.equation_color(8), None);
    assert!(graph.set_equation_color(1, 5));
    assert_eq!(graph.equation_color(1), Some(5));
    assert!(!graph.set_equation_color(1, EQUATION_PALETTE_LEN));
    assert!(!graph.set_equation_color(9, 0));
    assert!(graph.is_equation_visible(0));
    assert!(graph.toggle_equation_visibility(0));
    assert!(!graph.is_equation_visible(0));
    assert!(graph.set_equation_visible(0, true));
    assert!(graph.is_equation_visible(0));
    assert!(!graph.toggle_equation_visibility(9));
    graph.set_equation(0, "x^3").unwrap();
    assert_eq!(graph.equation_color(0), Some(0));
}

#[test]
fn removing_before_or_at_active_keeps_selection_valid() {
    let mut graph = Graphing::new();
    graph.add_equation("x").unwrap();
    graph.add_equation("x^3").unwrap();
    assert_eq!(graph.active_equation(), 2);
    graph.set_active_equation(1);
    assert!(graph.remove_equation(0));
    assert_eq!(graph.active_equation(), 0);
    assert_eq!(graph.expression(), "x");
    graph.set_active_equation(1);
    assert!(graph.remove_equation(1));
    assert_eq!(graph.active_equation(), 0);
    assert_eq!(graph.expression(), "x");
}

#[test]
fn trig_angle_units_and_inverse_functions_follow_settings() {
    let mut graph = Graphing::new();
    assert_eq!(graph.angle_unit(), AngleUnit::Degrees);
    graph.set_expression("sin(90)").unwrap();
    assert!((graph.evaluate(0.0).unwrap() - 1.0).abs() < 1e-9);
    graph.set_angle_unit(AngleUnit::Radians);
    graph.set_expression("sin(pi/2)").unwrap();
    assert!((graph.evaluate(0.0).unwrap() - 1.0).abs() < 1e-9);
    graph.set_angle_unit(AngleUnit::Gradians);
    graph.set_expression("sin(100)").unwrap();
    assert!((graph.evaluate(0.0).unwrap() - 1.0).abs() < 1e-9);
    graph.set_angle_unit(AngleUnit::Degrees);
    graph.set_expression("asin(1)").unwrap();
    assert!((graph.evaluate(0.0).unwrap() - 90.0).abs() < 1e-9);
    graph.set_expression("tanh(0)").unwrap();
    assert_eq!(graph.evaluate(0.0), Ok(0.0));
    graph.set_expression("cosh(0)").unwrap();
    assert_eq!(graph.evaluate(0.0), Ok(1.0));
    graph.set_expression("asin(2)").unwrap();
    assert!(matches!(graph.evaluate(0.0), Err(GraphError::Domain(_))));
}

#[test]
fn additional_functions_and_log_bases_evaluate() {
    let mut graph = Graphing::new().with_angle_unit(AngleUnit::Radians);
    for (expression, x, expected) in [
        ("floor(2.9)", 0.0, 2.0),
        ("ceil(2.1)", 0.0, 3.0),
        ("ceiling(-2.1)", 0.0, -2.0),
        ("cbrt(-8)", 0.0, -2.0),
        ("root(27, 3)", 0.0, 3.0),
        ("log(8, 2)", 0.0, 3.0),
        ("log2(16)", 0.0, 4.0),
        ("log10(1000)", 0.0, 3.0),
        ("exp2(5)", 0.0, 32.0),
        ("exp10(3)", 0.0, 1000.0),
        ("asinh(0)", 0.0, 0.0),
        ("acosh(1)", 0.0, 0.0),
        ("atanh(0)", 0.0, 0.0),
        ("2^x", 3.0, 8.0),
        ("e^x", 1.0, std::f64::consts::E),
        ("10^x", 2.0, 100.0),
        ("0.5+2^x", 3.0, 8.5),
    ] {
        graph.set_expression(expression).unwrap();
        let actual = graph.evaluate(x).unwrap();
        assert!((actual - expected).abs() < 1e-9, "{expression} => {actual}");
    }
    graph.set_expression("sec(0)").unwrap();
    assert!((graph.evaluate(0.0).unwrap() - 1.0).abs() < 1e-9);
    graph.set_expression("csc(pi/2)").unwrap();
    assert!((graph.evaluate(0.0).unwrap() - 1.0).abs() < 1e-9);
    graph.set_expression("cot(pi/4)").unwrap();
    assert!((graph.evaluate(0.0).unwrap() - 1.0).abs() < 1e-9);
    graph.set_expression("asec(2)").unwrap();
    assert!((graph.evaluate(0.0).unwrap() - std::f64::consts::FRAC_PI_3).abs() < 1e-9);
    graph.set_expression("acsc(2)").unwrap();
    assert!((graph.evaluate(0.0).unwrap() - std::f64::consts::FRAC_PI_6).abs() < 1e-9);
    graph.set_expression("acot(1)").unwrap();
    assert!((graph.evaluate(0.0).unwrap() - std::f64::consts::FRAC_PI_4).abs() < 1e-9);
    graph.set_expression("acosh(0)").unwrap();
    assert!(matches!(graph.evaluate(0.0), Err(GraphError::Domain(_))));
    graph.set_expression("atanh(1)").unwrap();
    assert!(matches!(graph.evaluate(0.0), Err(GraphError::Domain(_))));
    graph.set_expression("root(-8, 2)").unwrap();
    assert!(matches!(graph.evaluate(0.0), Err(GraphError::Domain(_))));
}

#[test]
fn equality_and_y_variable_parse_and_evaluate() {
    let mut graph = Graphing::new();
    graph.set_expression("y = x^2").unwrap();
    assert_eq!(graph.evaluate(3.0), Ok(9.0));
    assert_eq!(graph.sample(0.0, 2.0, 3)[2], Some((2.0, 4.0)));
    graph.set_expression("x^2 = y").unwrap();
    assert_eq!(graph.evaluate(3.0), Ok(9.0));
    assert_eq!(graph.equation(0), Some("x^2 = y"));
    graph.set_expression("x^2 + y^2 = 1").unwrap();
    assert!(graph.is_implicit(0));
    assert!(matches!(graph.evaluate(0.0), Err(GraphError::Domain(_))));
    assert_eq!(graph.evaluate_at(0, 1.0, 0.0), Ok(0.0));
    assert_eq!(graph.evaluate_at(0, 0.0, 0.0), Ok(-1.0));
    assert!(graph.set_expression("y = ").is_err());
    assert_eq!(graph.equation(0), Some("x^2 + y^2 = 1"));
    assert!(graph.set_expression("1 = 2 = 3").is_err());
}

#[test]
fn inequality_comparisons_evaluate_to_boolean_values() {
    let mut graphing = graph("x >= 1");
    assert_eq!(graphing.evaluate(2.0), Ok(1.0));
    assert_eq!(graphing.evaluate(0.0), Ok(0.0));
    assert_eq!(graph("x < 1").evaluate(0.0), Ok(1.0));
    assert_eq!(graph("x <= 1").evaluate(1.0), Ok(1.0));
    assert_eq!(graph("x > x").evaluate(1.0), Ok(0.0));
    assert!(graphing.set_expression("x >= ").is_err());
    assert_eq!(graphing.expression(), "x >= 1");
}

#[test]
fn comparison_operator_is_exposed_for_inequalities_only() {
    assert_eq!(graph("x >= 1").comparison_op(0), Some(CompareOp::Ge));
    assert_eq!(graph("x <= 1").comparison_op(0), Some(CompareOp::Le));
    assert_eq!(graph("x > 1").comparison_op(0), Some(CompareOp::Gt));
    assert_eq!(graph("x < 1").comparison_op(0), Some(CompareOp::Lt));
    let quadratic = graph("x^2");
    assert_eq!(quadratic.comparison_op(0), None);
    assert!(!quadratic.is_comparison(0));
    assert!(graph("x >= 1").is_comparison(0));
    assert_eq!(graph("x >= 1").evaluate_comparison(0, 2.0), Ok(true));
    assert_eq!(graph("x >= 1").evaluate_comparison(0, 0.0), Ok(false));
    assert_eq!(CompareOp::Ge.label(), ">=");
    assert!(CompareOp::Ge.includes_equality());
    assert!(!CompareOp::Gt.includes_equality());
    assert!(CompareOp::Gt.holds(2.0, 1.0));
    assert!(!CompareOp::Le.holds(2.0, 1.0));
}
