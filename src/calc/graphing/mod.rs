mod analysis;
mod cache;
mod drafts;
mod editor;
mod eval;
mod export;
mod expr;
mod functions;
mod implicit;
mod keypad;
mod layout;
mod operators;
mod plot;
mod range;
mod scene;
mod settings;
mod shading;
mod table;
mod trace;
mod viewport;
mod yrange;

use std::fmt;

use crate::calc::AngleUnit;

use expr::Expr;

pub use analysis::{
    ANALYSIS_SAMPLES, AnalysisPoint, FunctionAnalysis, Interval, MonotonicInterval, Monotonicity,
    ObliqueAsymptote, Parity, analyze, analyze_active,
};
pub use cache::PlotCache;
pub use drafts::DraftState;
pub use editor::ExpressionEditor;
pub use export::{RasterImage, export_png, rasterize_scene};
pub use expr::CompareOp;
pub use keypad::{
    GRAPH_KEYPAD, GRAPH_KEYPAD_COLUMNS, GRAPH_KEYPAD_ROWS, GraphKey, GraphKeyAction, GraphKeyKind,
    backspace, edit_expression, edit_expression_at, insert_token,
};
pub use layout::{GraphLayout, GraphTab, LayoutRect, LayoutSize};
pub use operators::{FUNC_ITEMS, INEQUALITY_ITEMS, OperatorItem, OperatorMenu, TRIG_ITEMS};
pub use plot::{
    EQUATION_PALETTE_DARK, EQUATION_PALETTE_LEN, EQUATION_PALETTE_LIGHT, PLOT_SAMPLES,
    auto_y_range, auto_y_range_for, clip_segment, equation_rgb, normalize_point, resolved_y_range,
    y_to_fraction,
};
pub use range::{RangeError, edited_range, parse_bound};
pub use scene::{
    PlotAlign, PlotBounds, PlotOp, PlotOptions, PlotPalette, PlotScene, Rgb, build_plot_scene,
    plot_scene,
};
pub use settings::{GraphSettings, LineThickness, PlotTheme};
pub use shading::{SHADE_SAMPLES, ShadeBand, blend_shade, shade_bands};
pub use table::{
    DEFAULT_TABLE_ROWS, MAX_TABLE_ROWS, MIN_TABLE_ROWS, TableRow, clamp_table_rows, format_row,
    table_rows, table_rows_in_viewport,
};
pub use trace::{
    TRACE_FINE_STEP_FRACTION, TRACE_STEP_FRACTION, TraceCursor, TraceResult, format_coordinate,
    trace_at, trace_nearest,
};
pub use viewport::{
    MAX_ZOOM_SPAN, MIN_ZOOM_SPAN, Viewport, ZOOM_STEP_FACTOR, axis_ticks, format_tick, nice_step,
    scroll_zoom_factor,
};
pub use yrange::{YRange, YRangeError};

pub const MAX_EQUATIONS: usize = 14;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphError {
    Parse(String),
    Limit(String),
    DivisionByZero,
    Domain(String),
    NonFinite,
}

impl GraphError {
    pub fn message(&self) -> &str {
        match self {
            GraphError::Parse(message) | GraphError::Limit(message) => message,
            GraphError::DivisionByZero => "division by zero",
            GraphError::Domain(message) => message,
            GraphError::NonFinite => "result is not a finite number",
        }
    }
}

impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for GraphError {}

#[derive(Debug, Clone, PartialEq)]
struct Equation {
    expression: String,
    ast: Option<Expr>,
    implicit: bool,
    color: usize,
    visible: bool,
}

impl Equation {
    fn empty(color: usize) -> Self {
        Self {
            expression: String::new(),
            ast: None,
            implicit: false,
            color,
            visible: true,
        }
    }

    fn parse(expression: &str, color: usize) -> Result<Self, GraphError> {
        if expression.trim().is_empty() {
            return Ok(Self::empty(color));
        }
        let parsed = expr::parse(expression)?;
        let (ast, implicit) = if let Some(rhs) = parsed.explicit_y_rhs() {
            (Some(rhs.clone()), false)
        } else if parsed.is_equal() {
            (Some(parsed), true)
        } else {
            (Some(parsed), false)
        };
        Ok(Self {
            expression: expression.to_string(),
            ast,
            implicit,
            color,
            visible: true,
        })
    }

    fn clear(&mut self) {
        self.expression.clear();
        self.ast = None;
        self.implicit = false;
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Graphing {
    equations: Vec<Equation>,
    active: usize,
    settings: GraphSettings,
}

impl Default for Graphing {
    fn default() -> Self {
        Self::new()
    }
}

impl Graphing {
    pub fn new() -> Self {
        Self {
            equations: vec![Equation::empty(0)],
            active: 0,
            settings: GraphSettings::default(),
        }
    }

    pub fn settings(&self) -> GraphSettings {
        self.settings
    }

    pub fn set_settings(&mut self, settings: GraphSettings) {
        self.settings = settings;
    }

    pub fn angle_unit(&self) -> AngleUnit {
        self.settings.angle_unit
    }

    pub fn set_angle_unit(&mut self, angle_unit: AngleUnit) {
        self.settings.angle_unit = angle_unit;
    }

    pub fn with_angle_unit(mut self, angle_unit: AngleUnit) -> Self {
        self.settings.angle_unit = angle_unit;
        self
    }

    pub fn show_grid(&self) -> bool {
        self.settings.show_grid
    }

    pub fn toggle_grid(&mut self) {
        self.settings.toggle_grid();
    }

    pub fn plot_theme(&self) -> PlotTheme {
        self.settings.plot_theme
    }

    pub fn set_plot_theme(&mut self, plot_theme: PlotTheme) {
        self.settings.plot_theme = plot_theme;
    }

    pub fn cycle_plot_theme(&mut self) {
        self.settings.plot_theme = self.settings.plot_theme.next();
    }

    pub fn line_thickness(&self) -> LineThickness {
        self.settings.line_thickness
    }

    pub fn set_line_thickness(&mut self, line_thickness: LineThickness) {
        self.settings.line_thickness = line_thickness;
    }

    pub fn cycle_line_thickness(&mut self) {
        self.settings.line_thickness = self.settings.line_thickness.next();
    }

    pub fn equation_count(&self) -> usize {
        self.equations.len()
    }

    pub fn max_equations(&self) -> usize {
        MAX_EQUATIONS
    }

    pub fn can_add_equation(&self) -> bool {
        self.equations.len() < MAX_EQUATIONS
    }

    pub fn equation(&self, index: usize) -> Option<&str> {
        self.equations
            .get(index)
            .map(|equation| equation.expression.as_str())
    }

    pub fn active_equation(&self) -> usize {
        self.active
    }

    pub fn expression(&self) -> &str {
        &self.equations[self.active].expression
    }

    /// Parses and stores `expression` in the active equation slot. On error the previous
    /// valid expression is kept. An empty expression clears the slot.
    pub fn set_expression(&mut self, expression: &str) -> Result<(), GraphError> {
        self.set_equation(self.active, expression)
    }

    pub fn set_equation(&mut self, index: usize, expression: &str) -> Result<(), GraphError> {
        let slot = self
            .equations
            .get_mut(index)
            .ok_or_else(|| GraphError::Parse(format!("equation index {index} out of range")))?;
        if expression.trim().is_empty() {
            slot.clear();
            return Ok(());
        }
        let color = slot.color;
        let visible = slot.visible;
        let mut equation = Equation::parse(expression, color)?;
        equation.visible = visible;
        *slot = equation;
        Ok(())
    }

    /// Adds an equation and selects it as active. Empty text creates a blank row.
    pub fn add_equation(&mut self, expression: &str) -> Result<usize, GraphError> {
        if self.equations.len() >= MAX_EQUATIONS {
            return Err(GraphError::Limit(format!(
                "at most {MAX_EQUATIONS} equations are allowed"
            )));
        }
        let color = self.equations.len() % EQUATION_PALETTE_LEN;
        let equation = Equation::parse(expression, color)?;
        self.equations.push(equation);
        self.active = self.equations.len() - 1;
        Ok(self.active)
    }

    pub fn set_active_equation(&mut self, index: usize) -> bool {
        if index < self.equations.len() {
            self.active = index;
            true
        } else {
            false
        }
    }

    /// Removes an equation while keeping at least one equation. Active selection shifts
    /// to stay on a valid index.
    pub fn remove_equation(&mut self, index: usize) -> bool {
        if self.equations.len() <= 1 || index >= self.equations.len() {
            return false;
        }
        self.equations.remove(index);
        if self.active > index {
            self.active -= 1;
        } else if self.active == index {
            self.active = index.min(self.equations.len() - 1);
        }
        true
    }

    pub fn equation_color(&self, index: usize) -> Option<usize> {
        self.equations.get(index).map(|equation| equation.color)
    }

    pub fn set_equation_color(&mut self, index: usize, color: usize) -> bool {
        if color >= EQUATION_PALETTE_LEN {
            return false;
        }
        let Some(equation) = self.equations.get_mut(index) else {
            return false;
        };
        equation.color = color;
        true
    }

    pub fn is_equation_visible(&self, index: usize) -> bool {
        self.equations
            .get(index)
            .is_some_and(|equation| equation.visible)
    }

    pub fn set_equation_visible(&mut self, index: usize, visible: bool) -> bool {
        let Some(equation) = self.equations.get_mut(index) else {
            return false;
        };
        equation.visible = visible;
        true
    }

    pub fn toggle_equation_visibility(&mut self, index: usize) -> bool {
        let Some(equation) = self.equations.get_mut(index) else {
            return false;
        };
        equation.visible = !equation.visible;
        true
    }

    pub fn has_visible_implicit(&self) -> bool {
        self.equations
            .iter()
            .any(|equation| equation.implicit && equation.visible && equation.ast.is_some())
    }

    pub fn is_implicit(&self, index: usize) -> bool {
        self.equations
            .get(index)
            .is_some_and(|equation| equation.implicit)
    }

    pub fn is_empty_equation(&self, index: usize) -> bool {
        self.equations
            .get(index)
            .is_some_and(|equation| equation.ast.is_none())
    }

    pub fn evaluate(&self, x: f64) -> Result<f64, GraphError> {
        self.evaluate_equation(self.active, x)
    }

    pub fn evaluate_equation(&self, index: usize, x: f64) -> Result<f64, GraphError> {
        if !x.is_finite() {
            return Err(GraphError::NonFinite);
        }
        let equation = self
            .equations
            .get(index)
            .ok_or_else(|| GraphError::Parse(format!("equation index {index} out of range")))?;
        if equation.implicit {
            return Err(GraphError::Domain(
                "implicit equations require two-dimensional sampling".to_string(),
            ));
        }
        let ast = equation
            .ast
            .as_ref()
            .ok_or_else(|| GraphError::Parse("expression is empty".to_string()))?;
        ast.evaluate(x, 0.0, self.settings.angle_unit)
    }

    /// Evaluates the equation at a full `(x, y)` point. Explicit equations ignore `y`;
    /// implicit equalities return their signed residual.
    pub fn evaluate_at(&self, index: usize, x: f64, y: f64) -> Result<f64, GraphError> {
        if !x.is_finite() || !y.is_finite() {
            return Err(GraphError::NonFinite);
        }
        let equation = self
            .equations
            .get(index)
            .ok_or_else(|| GraphError::Parse(format!("equation index {index} out of range")))?;
        let ast = equation
            .ast
            .as_ref()
            .ok_or_else(|| GraphError::Parse("expression is empty".to_string()))?;
        ast.evaluate(x, y, self.settings.angle_unit)
    }

    /// Comparison operator at the root of equation `index`, if it is an inequality.
    pub fn comparison_op(&self, index: usize) -> Option<CompareOp> {
        self.equations.get(index)?.ast.as_ref()?.comparison_op()
    }

    pub fn is_comparison(&self, index: usize) -> bool {
        self.comparison_op(index).is_some()
    }

    /// Evaluates a comparison equation as a boolean predicate. Non-comparison
    /// expressions report whether their numeric value is non-zero.
    pub fn evaluate_comparison(&self, index: usize, x: f64) -> Result<bool, GraphError> {
        if !x.is_finite() {
            return Err(GraphError::NonFinite);
        }
        let equation = self
            .equations
            .get(index)
            .ok_or_else(|| GraphError::Parse(format!("equation index {index} out of range")))?;
        let ast = equation
            .ast
            .as_ref()
            .ok_or_else(|| GraphError::Parse("expression is empty".to_string()))?;
        ast.comparison_holds(x, self.settings.angle_unit)
    }

    /// Samples `samples` evenly spaced x values from `x_min` to `x_max`, including both
    /// endpoints. Undefined points or errors become `None`. Zero samples returns an empty
    /// vector; one sample evaluates at `x_min`.
    pub fn sample(&self, x_min: f64, x_max: f64, samples: usize) -> Vec<Option<(f64, f64)>> {
        self.sample_equation(self.active, x_min, x_max, samples)
    }

    pub fn sample_equation(
        &self,
        index: usize,
        x_min: f64,
        x_max: f64,
        samples: usize,
    ) -> Vec<Option<(f64, f64)>> {
        if samples == 0 {
            return Vec::new();
        }
        if self.is_implicit(index) || self.is_empty_equation(index) {
            return vec![None; samples];
        }
        let mut points = Vec::with_capacity(samples);
        for sample_index in 0..samples {
            let x = if sample_index == 0 {
                x_min
            } else if sample_index == samples - 1 {
                x_max
            } else {
                let ratio = sample_index as f64 / (samples - 1) as f64;
                x_min + (x_max - x_min) * ratio
            };
            points.push(self.evaluate_equation(index, x).ok().map(|y| (x, y)));
        }
        points
    }

    pub fn sample_all(
        &self,
        x_min: f64,
        x_max: f64,
        samples: usize,
    ) -> Vec<Vec<Option<(f64, f64)>>> {
        (0..self.equations.len())
            .map(|index| self.sample_equation(index, x_min, x_max, samples))
            .collect()
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
