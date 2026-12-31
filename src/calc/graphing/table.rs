use super::implicit::{implicit_y_at_x, implicit_y_bounds};
use super::trace::format_coordinate;
use super::{Graphing, Viewport};

pub const DEFAULT_TABLE_ROWS: usize = 13;
pub const MIN_TABLE_ROWS: usize = 3;
pub const MAX_TABLE_ROWS: usize = 101;

/// Clamps a requested table row count to a readable range with at least both endpoints.
pub fn clamp_table_rows(rows: usize) -> usize {
    rows.clamp(MIN_TABLE_ROWS, MAX_TABLE_ROWS)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TableRow {
    pub x: f64,
    pub y: Option<f64>,
}

/// Samples `rows` evenly spaced x values across `[x_min, x_max]` including both
/// endpoints. Undefined evaluations are kept as rows with `y = None`.
pub fn table_rows(graph: &Graphing, x_min: f64, x_max: f64, rows: usize) -> Vec<TableRow> {
    table_rows_with_bounds(graph, x_min, x_max, None, rows)
}

/// Like [`table_rows`] but resolves implicit-curve branches inside the viewport's
/// vertical range.
pub fn table_rows_in_viewport(graph: &Graphing, viewport: Viewport, rows: usize) -> Vec<TableRow> {
    table_rows_with_bounds(
        graph,
        viewport.x_min(),
        viewport.x_max(),
        Some(implicit_y_bounds(viewport)),
        rows,
    )
}

fn table_rows_with_bounds(
    graph: &Graphing,
    x_min: f64,
    x_max: f64,
    y_bounds: Option<(f64, f64)>,
    rows: usize,
) -> Vec<TableRow> {
    if rows == 0 || !x_min.is_finite() || !x_max.is_finite() {
        return Vec::new();
    }
    let active = graph.active_equation();
    let implicit = graph.is_implicit(active);
    let (y_min, y_max) = y_bounds.unwrap_or_else(|| {
        let half = ((x_max - x_min) * 0.5).abs().max(1e-6);
        (-half, half)
    });
    (0..rows)
        .map(|index| {
            let x = if rows == 1 || index == 0 {
                x_min
            } else if index == rows - 1 {
                x_max
            } else {
                let ratio = index as f64 / (rows - 1) as f64;
                x_min + (x_max - x_min) * ratio
            };
            let y = if implicit {
                implicit_y_at_x(graph, active, x, y_min, y_max)
            } else {
                graph.evaluate(x).ok()
            };
            TableRow { x, y }
        })
        .collect()
}

/// Formats one table row as compact `(x, f(x))` text cells.
pub fn format_row(row: &TableRow) -> (String, String) {
    let y = match row.y {
        Some(value) => format_coordinate(value),
        None => "undefined".to_string(),
    };
    (format_coordinate(row.x), y)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn graph(expression: &str) -> Graphing {
        let mut graphing = Graphing::new();
        graphing.set_expression(expression).unwrap();
        graphing
    }

    #[test]
    fn rows_span_viewport_endpoints_evenly() {
        let rows = table_rows(&graph("x^2"), -2.0, 2.0, 5);
        let xs: Vec<f64> = rows.iter().map(|row| row.x).collect();
        assert_eq!(xs, vec![-2.0, -1.0, 0.0, 1.0, 2.0]);
        let ys: Vec<Option<f64>> = rows.iter().map(|row| row.y).collect();
        assert_eq!(
            ys,
            vec![Some(4.0), Some(1.0), Some(0.0), Some(1.0), Some(4.0)]
        );
    }

    #[test]
    fn rows_keep_undefined_points_and_handle_empty_requests() {
        let rows = table_rows(&graph("1/x"), -1.0, 1.0, 3);
        assert_eq!(rows[1], TableRow { x: 0.0, y: None });
        assert_eq!(
            format_row(&rows[1]),
            ("0".to_string(), "undefined".to_string())
        );
        let point = table_rows(&graph("2x"), 3.0, 9.0, 1);
        assert_eq!(point.len(), 1);
        assert_eq!(point[0].x, 3.0);
        assert!(table_rows(&graph("x"), -1.0, 1.0, 0).is_empty());
        assert!(table_rows(&graph("x"), f64::NAN, 1.0, 3).is_empty());
    }

    #[test]
    fn rows_follow_expression_and_format_coordinates() {
        let rows = table_rows(&graph("x/4"), 0.0, 1.0, 5);
        assert_eq!(
            format_row(&rows[2]),
            ("0.5".to_string(), "0.125".to_string())
        );
        let large = TableRow {
            x: 1.0e7,
            y: Some(1.5),
        };
        assert!(format_row(&large).0.contains('e'));
        assert_eq!(format_row(&large).1, "1.5");
    }

    #[test]
    fn row_counts_are_clamped_to_supported_bounds() {
        assert_eq!(clamp_table_rows(0), MIN_TABLE_ROWS);
        assert_eq!(clamp_table_rows(13), 13);
        assert_eq!(clamp_table_rows(1000), MAX_TABLE_ROWS);
    }

    #[test]
    fn implicit_circle_table_resolves_single_visible_branch_per_column() {
        let mut circle = Graphing::new();
        circle.set_expression("x^2 + y^2 = 1").unwrap();
        let viewport = Viewport::from_ranges(-1.0, 1.0, -1.5, 1.5).unwrap();
        let rows = table_rows_in_viewport(&circle, viewport, 5);
        assert_eq!(rows.len(), 5);
        let center = rows[2];
        assert_eq!(center.x, 0.0);
        let y = center.y.expect("circle intersects x = 0");
        assert!((y - 1.0).abs() < 1e-3);
        let edge = rows[0];
        assert_eq!(edge.x, -1.0);
        assert!(edge.y.is_some_and(|value| value.abs() < 0.1));
        let outside = table_rows(&circle, -2.0, 2.0, 3);
        assert!(outside[0].y.is_none());
        assert!(outside[1].y.is_some());
        assert!(outside[2].y.is_none());
    }
}
