use super::*;
use crate::calc::Graphing;
use crate::calc::graphing::{TraceCursor, Viewport};

fn palette() -> PlotPalette {
    PlotPalette {
        background: Rgb(255, 255, 255),
        border: Rgb(200, 200, 200),
        axis: Rgb(100, 100, 100),
        label: Rgb(120, 120, 120),
        text: Rgb(0, 0, 0),
        accent: Rgb(0, 103, 192),
    }
}

fn bounds() -> PlotBounds {
    PlotBounds {
        width: 350.0,
        height: 372.0,
    }
}

#[test]
fn scene_contains_grid_curve_and_trace_ops() {
    let mut graph = Graphing::new();
    graph.set_expression("x^2").unwrap();
    let viewport = Viewport::default();
    let ops = plot_scene(bounds(), &graph, viewport, 0, None, &palette(), false);
    assert!(
        ops.iter()
            .any(|op| matches!(op, PlotOp::Text { text, .. } if text == "0"))
    );
    assert!(
        ops.iter()
            .any(|op| matches!(op, PlotOp::Line { color, .. } if *color == Rgb(0, 103, 192)))
    );
    assert!(matches!(
        ops.last(),
        Some(PlotOp::Rect {
            stroke: Some(_),
            ..
        })
    ));

    let cursor = TraceCursor::at_fraction(0.5);
    let trace = cursor.trace(&graph, &viewport);
    let ops = plot_scene(
        bounds(),
        &graph,
        viewport,
        0,
        Some(&trace),
        &palette(),
        false,
    );
    assert!(ops.iter().any(|op| matches!(op, PlotOp::Circle { .. })));
    let empty = plot_scene(
        PlotBounds {
            width: 0.0,
            ..bounds()
        },
        &graph,
        viewport,
        0,
        None,
        &palette(),
        false,
    );
    assert!(empty.is_empty());
}

#[test]
fn multiple_equations_use_distinct_curve_colors() {
    let mut graph = Graphing::new();
    graph.set_expression("x^2").unwrap();
    graph.add_equation("2x").unwrap();
    let ops = plot_scene(
        bounds(),
        &graph,
        Viewport::default(),
        1,
        None,
        &palette(),
        true,
    );
    let colors: Vec<Rgb> = ops
        .iter()
        .filter_map(|op| match op {
            PlotOp::Line { color, width, .. } if *width >= 1.8 => Some(*color),
            _ => None,
        })
        .collect();
    assert!(colors.contains(&Rgb(76, 194, 255)));
    assert!(colors.contains(&Rgb(80, 200, 120)));
}

#[test]
fn plot_options_override_y_range_and_can_hide_the_grid() {
    let graph = Graphing::new();
    let viewport = Viewport::default();
    let manual = PlotOptions {
        y_range: YRange::Manual {
            min: -1.0,
            max: 1.0,
        },
        show_grid: true,
        line_thickness: crate::calc::graphing::LineThickness::Medium,
    };
    let ops = build_plot_scene(PlotScene {
        bounds: bounds(),
        graph: &graph,
        viewport,
        active: 0,
        trace: None,
        palette: &palette(),
        dark: false,
        options: manual,
    });
    assert!(ops.iter().any(|op| matches!(
        op,
        PlotOp::Text { text, .. } if text == "1"
    )));
    let scene = |options| {
        build_plot_scene(PlotScene {
            bounds: bounds(),
            graph: &graph,
            viewport,
            active: 0,
            trace: None,
            palette: &palette(),
            dark: false,
            options,
        })
    };
    let with_grid = scene(PlotOptions::default());
    assert!(with_grid.iter().any(|op| matches!(
        op,
        PlotOp::Line { color, .. } if *color == palette().border
    )));
    let no_grid = scene(PlotOptions {
        y_range: YRange::Auto,
        show_grid: false,
        line_thickness: crate::calc::graphing::LineThickness::Medium,
    });
    assert!(no_grid.iter().all(|op| !matches!(
        op,
        PlotOp::Line { color, .. } if *color == palette().border
    )));
    assert!(no_grid.len() < with_grid.len());
}

#[test]
fn inequality_scenes_shade_true_region_with_theme_blended_fill() {
    let mut graph = Graphing::new();
    graph.set_expression("x >= 1").unwrap();
    let viewport = Viewport::default();
    let ops = plot_scene(bounds(), &graph, viewport, 0, None, &palette(), false);
    let curve = Rgb(0, 103, 192);
    let expected_fill = blend_shade(curve, palette().background, SHADE_STRENGTH);
    let shade = ops.iter().find_map(|op| match op {
        PlotOp::Rect {
            min,
            max,
            fill: Some(fill),
            stroke: None,
        } => Some((*min, *max, *fill)),
        _ => None,
    });
    let (min, max, fill) = shade.expect("inequality shading rect");
    assert_eq!(fill, expected_fill);
    assert_eq!(min.1, 0.0);
    assert_eq!(max.1, bounds().height);
    assert!(max.0 >= bounds().width - 1e-4);
    assert!(
        (min.0 - bounds().width * 0.55).abs() < 1.0,
        "min x {}",
        min.0
    );
    assert!(ops.iter().any(|op| matches!(
        op,
        PlotOp::Line { from, to, color, .. }
            if *color == curve
                && (from.0 - to.0).abs() < 1e-4
                && from.1 == 0.0
                && to.1 == bounds().height
    )));
}

#[test]
fn inequality_scenes_cover_all_operators_and_dark_palettes() {
    let viewport = Viewport::default();
    for expression in ["x >= 1", "x <= -1", "x > 0", "x < 0"] {
        let mut graph = Graphing::new();
        graph.set_expression(expression).unwrap();
        let ops = plot_scene(bounds(), &graph, viewport, 0, None, &palette(), false);
        let shaded: Vec<_> = ops
            .iter()
            .filter_map(|op| match op {
                PlotOp::Rect {
                    min,
                    max,
                    fill: Some(fill),
                    stroke: None,
                } => Some((*min, *max, *fill)),
                _ => None,
            })
            .collect();
        assert!(!shaded.is_empty(), "missing shading for {expression}");
        assert!(
            shaded
                .iter()
                .all(|(min, max, _)| max.0 > min.0 && max.1 > min.1)
        );
    }
    let mut graph = Graphing::new();
    graph.set_expression("x >= 1").unwrap();
    let dark_palette = PlotPalette {
        background: Rgb(32, 32, 32),
        ..palette()
    };
    let ops = plot_scene(bounds(), &graph, viewport, 0, None, &dark_palette, true);
    let dark_fill = ops.iter().find_map(|op| match op {
        PlotOp::Rect {
            fill: Some(fill),
            stroke: None,
            ..
        } => Some(*fill),
        _ => None,
    });
    assert_eq!(
        dark_fill,
        Some(blend_shade(
            Rgb(76, 194, 255),
            dark_palette.background,
            SHADE_STRENGTH
        ))
    );
    assert_eq!(
        blend_shade(Rgb(76, 194, 255), dark_palette.background, SHADE_STRENGTH),
        Rgb(42, 68, 81)
    );
}

#[test]
fn regular_equations_still_draw_curves_without_shading_fills() {
    let mut graph = Graphing::new();
    graph.set_expression("x^2").unwrap();
    let ops = plot_scene(
        bounds(),
        &graph,
        Viewport::default(),
        0,
        None,
        &palette(),
        false,
    );
    assert!(
        ops.iter()
            .all(|op| !matches!(op, PlotOp::Rect { fill: Some(_), .. }))
    );
    assert!(ops.iter().any(|op| matches!(
        op,
        PlotOp::Line { color, width, .. }
            if *color == Rgb(0, 103, 192) && *width >= 1.8
    )));
}

#[test]
fn palette_has_fourteen_ordered_colors_with_green_second() {
    use crate::calc::graphing::{EQUATION_PALETTE_LEN, equation_rgb};
    assert_eq!(EQUATION_PALETTE_LEN, 14);
    let light: std::collections::BTreeSet<_> = (0..EQUATION_PALETTE_LEN)
        .map(|i| equation_rgb(i, false))
        .collect();
    let dark: std::collections::BTreeSet<_> = (0..EQUATION_PALETTE_LEN)
        .map(|i| equation_rgb(i, true))
        .collect();
    assert_eq!(light.len(), 14);
    assert_eq!(dark.len(), 14);
    assert_eq!(equation_rgb(0, false), (0, 103, 192));
    let (r, g, b) = equation_rgb(1, false);
    assert!(g > r && g > b, "second color must be green");
    let (r, g, b) = equation_rgb(1, true);
    assert!(g > r && g > b, "dark second color must be green");
    assert_eq!(equation_rgb(15, false), equation_rgb(1, false));
}

#[test]
fn grid_off_keeps_tick_labels_and_axes_and_draws_axis_labels() {
    let mut graph = Graphing::new();
    graph.set_expression("x^2").unwrap();
    let ops = build_plot_scene(PlotScene {
        bounds: bounds(),
        graph: &graph,
        viewport: Viewport::default(),
        active: 0,
        trace: None,
        palette: &palette(),
        dark: false,
        options: PlotOptions {
            show_grid: false,
            ..PlotOptions::default()
        },
    });
    assert!(ops.iter().all(|op| !matches!(
        op, PlotOp::Line { color, .. } if *color == palette().border
    )));
    assert!(
        ops.iter()
            .any(|op| matches!(op, PlotOp::Text { text, .. } if text == "0"))
    );
    assert!(
        ops.iter()
            .any(|op| matches!(op, PlotOp::Text { text, .. } if text == "5"))
    );
    assert!(
        ops.iter()
            .any(|op| matches!(op, PlotOp::Text { text, .. } if text == "x"))
    );
    assert!(
        ops.iter()
            .any(|op| matches!(op, PlotOp::Text { text, .. } if text == "y"))
    );
}

#[test]
fn row_color_visibility_and_line_thickness_affect_scene() {
    use crate::calc::graphing::LineThickness;
    let mut graph = Graphing::new();
    graph.set_expression("x").unwrap();
    graph.add_equation("x + 1").unwrap();
    graph.set_equation_color(1, 3);
    let colored = plot_scene(
        bounds(),
        &graph,
        Viewport::default(),
        0,
        None,
        &palette(),
        false,
    );
    let (r, g, b) = crate::calc::graphing::equation_rgb(3, false);
    assert!(
        colored
            .iter()
            .any(|op| matches!(op, PlotOp::Line { color, .. } if *color == Rgb(r, g, b)))
    );
    graph.set_equation_visible(1, false);
    graph.set_active_equation(0);
    let hidden = plot_scene(
        bounds(),
        &graph,
        Viewport::default(),
        0,
        None,
        &palette(),
        false,
    );
    assert!(
        !hidden
            .iter()
            .any(|op| matches!(op, PlotOp::Line { color, .. } if *color == Rgb(r, g, b)))
    );
    let thick = build_plot_scene(PlotScene {
        bounds: bounds(),
        graph: &graph,
        viewport: Viewport::default(),
        active: 0,
        trace: None,
        palette: &palette(),
        dark: false,
        options: PlotOptions {
            line_thickness: LineThickness::Thick,
            ..PlotOptions::default()
        },
    });
    let widths: Vec<f32> = thick
        .iter()
        .filter_map(|op| match op {
            PlotOp::Line { width, .. } if *width > 2.0 => Some(*width),
            _ => None,
        })
        .collect();
    assert!(widths.iter().any(|width| *width > 3.0));
}

#[test]
fn implicit_equality_renders_contour_with_row_color() {
    let mut graph = Graphing::new();
    graph.set_expression("x^2 + y^2 = 1").unwrap();
    let viewport = Viewport::from_ranges(-2.0, 2.0, -2.0, 2.0).unwrap();
    let ops = plot_scene(bounds(), &graph, viewport, 0, None, &palette(), false);
    let curve = Rgb(0, 103, 192);
    let implicit_lines = ops
        .iter()
        .filter(|op| matches!(op, PlotOp::Line { color, .. } if *color == curve))
        .count();
    assert!(implicit_lines > 20);
    let auto_ops = plot_scene(
        bounds(),
        &graph,
        Viewport::default(),
        0,
        None,
        &palette(),
        false,
    );
    assert!(
        auto_ops
            .iter()
            .any(|op| matches!(op, PlotOp::Line { color, .. } if *color == curve))
    );
}
