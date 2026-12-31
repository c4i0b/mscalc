use std::cell::RefCell;

use eframe::egui;

use crate::calc::graphing::{
    DraftState, ExpressionEditor, FunctionAnalysis, GraphKeyAction, GraphTab, OperatorMenu,
    PlotCache, TraceCursor, TraceResult, Viewport, YRange, clamp_table_rows, edit_expression_at,
    edited_range, format_coordinate,
};
use crate::calc::{AngleUnit, Graphing};

#[derive(Debug)]
pub struct GraphingUi {
    pub input: String,
    pub error: Option<String>,
    pub viewport: Viewport,
    pub x_min_text: String,
    pub x_max_text: String,
    pub range_error: Option<String>,
    pub trace: Option<TraceCursor>,
    pub tracing: bool,
    pub show_table: bool,
    pub show_analysis: bool,
    pub table_rows: usize,
    pub tab: GraphTab,
    pub y_range: YRange,
    pub y_min_text: String,
    pub y_max_text: String,
    pub y_range_error: Option<String>,
    pub editor: ExpressionEditor,
    pub flyout: Option<OperatorMenu>,
    pub show_options: bool,
    pub color_picker: Option<usize>,
    pub analysis_overlay: Option<usize>,
    pub export_path: String,
    pub export_status: Option<String>,
    pub(super) save_dialog: Option<super::export_ui::SaveDialog>,
    pub last_plot_size: egui::Vec2,
    cache: RefCell<PlotCache>,
    drafts: DraftState,
}

impl GraphingUi {
    pub fn new(graph: &Graphing) -> Self {
        let viewport = Viewport::default();
        let input = graph.expression().to_string();
        Self {
            editor: ExpressionEditor::at_end(&input),
            input,
            error: None,
            x_min_text: format_coordinate(viewport.x_min()),
            x_max_text: format_coordinate(viewport.x_max()),
            viewport,
            range_error: None,
            trace: None,
            tracing: false,
            show_table: false,
            show_analysis: true,
            table_rows: crate::calc::graphing::DEFAULT_TABLE_ROWS,
            tab: GraphTab::default(),
            y_range: viewport.y_range(),
            y_min_text: String::new(),
            y_max_text: String::new(),
            y_range_error: None,
            flyout: None,
            show_options: false,
            color_picker: None,
            analysis_overlay: None,
            export_path: "calculator-graph.png".to_string(),
            export_status: None,
            save_dialog: None,
            last_plot_size: egui::vec2(320.0, 240.0),
            cache: RefCell::new(PlotCache::new()),
            drafts: DraftState::from_graph(graph),
        }
    }

    pub fn sync_range_inputs(&mut self) {
        let viewport = self.viewport;
        self.x_min_text = format_coordinate(viewport.x_min());
        self.x_max_text = format_coordinate(viewport.x_max());
        self.range_error = None;
    }

    pub fn sync_from_viewport(&mut self) {
        self.sync_range_inputs();
        self.y_range = self.viewport.y_range();
        match self.y_range {
            YRange::Auto => {
                self.y_min_text.clear();
                self.y_max_text.clear();
            }
            YRange::Manual { min, max } => {
                self.y_min_text = format_coordinate(min);
                self.y_max_text = format_coordinate(max);
            }
        }
        self.y_range_error = None;
    }

    pub fn apply_range(&mut self) {
        match edited_range(&self.x_min_text, &self.x_max_text) {
            Ok(viewport) => {
                self.viewport
                    .set_x_range(viewport.x_min(), viewport.x_max());
                self.sync_range_inputs();
            }
            Err(error) => self.range_error = Some(error.message()),
        }
    }

    pub fn apply_y_range(&mut self) {
        match YRange::from_text(&self.y_min_text, &self.y_max_text) {
            Ok(range) => {
                self.y_range = range;
                self.viewport.set_y_range(range);
                self.y_range_error = None;
                if let Some((min, max)) = range.bounds() {
                    self.y_min_text = format_coordinate(min);
                    self.y_max_text = format_coordinate(max);
                }
            }
            Err(error) => self.y_range_error = Some(error.message()),
        }
    }

    pub fn reset_y_range(&mut self) {
        self.y_range = YRange::Auto;
        self.viewport.reset_y();
        self.y_min_text.clear();
        self.y_max_text.clear();
        self.y_range_error = None;
    }

    pub fn sync_y_inputs(&mut self) {
        if self.viewport.is_y_auto() {
            self.y_min_text.clear();
            self.y_max_text.clear();
        }
        self.y_range = self.viewport.y_range();
        self.y_range_error = None;
    }

    pub fn reset_view(&mut self) {
        self.viewport.reset();
        self.sync_from_viewport();
        self.y_range = YRange::Auto;
    }

    /// Resets the vertical range to automatic fit while keeping the x window.
    pub fn auto_fit_y(&mut self) {
        self.reset_y_range();
    }

    fn auto_y(&mut self, graph: &Graphing) -> Option<(f64, f64)> {
        let mut cache = self.cache.borrow_mut();
        cache.sync(graph, self.viewport);
        cache.auto_y_range()
    }

    pub fn zoom_at(&mut self, graph: &Graphing, factor: f64, x_fraction: f64, y_fraction: f64) {
        let auto = self.auto_y(graph);
        self.viewport
            .zoom_2d_at_fraction(factor, x_fraction, y_fraction, auto);
        self.sync_from_viewport();
    }

    pub fn zoom_button(&mut self, graph: &Graphing, zoom_in: bool) {
        let auto = self.auto_y(graph);
        self.viewport.zoom_step(zoom_in, auto);
        self.sync_from_viewport();
    }

    pub fn pan_pixels(&mut self, graph: &Graphing, dx: f64, dy: f64, width: f64, height: f64) {
        let auto = self.auto_y(graph);
        self.viewport.pan_pixels_2d(dx, dy, width, height, auto);
        self.sync_from_viewport();
    }

    pub fn pan_by(&mut self, graph: &Graphing, x_fraction: f64, y_fraction: f64) {
        let auto = self.auto_y(graph);
        self.viewport.pan_2d(x_fraction, y_fraction, auto);
        self.sync_from_viewport();
    }

    /// Live resolved y bounds for the current expression and viewport.
    pub fn resolved_y_bounds(&self, graph: &Graphing) -> Option<(f64, f64)> {
        let auto = self.cached_auto_y(graph);
        self.viewport.y_range().resolve(auto)
    }

    fn cached_auto_y(&self, graph: &Graphing) -> Option<(f64, f64)> {
        let mut cache = self.cache.borrow_mut();
        cache.sync(graph, self.viewport);
        cache.auto_y_range()
    }

    /// Cached full analysis for one equation row in the current viewport.
    pub fn cached_analysis(&self, graph: &Graphing, index: usize) -> Option<FunctionAnalysis> {
        let mut cache = self.cache.borrow_mut();
        cache.analysis_for(graph, self.viewport, index).cloned()
    }

    pub(super) fn cache_mut<R>(&self, f: impl FnOnce(&mut PlotCache) -> R) -> R {
        let mut cache = self.cache.borrow_mut();
        f(&mut cache)
    }

    pub fn open_analysis(&mut self, index: usize) {
        self.analysis_overlay = Some(index);
    }

    pub fn close_analysis(&mut self) {
        self.analysis_overlay = None;
    }

    /// Formatted placeholder text for the y-min and y-max fields.
    pub fn y_placeholders(&self, graph: &Graphing) -> (String, String) {
        match self.resolved_y_bounds(graph) {
            Some((low, high)) => (format_coordinate(low), format_coordinate(high)),
            None => (String::new(), String::new()),
        }
    }

    pub fn move_cursor(&mut self, delta: i32) {
        self.editor.move_cursor(&self.input, delta);
    }

    pub fn set_cursor(&mut self, cursor: usize) {
        self.editor.set_cursor(&self.input, cursor);
    }

    /// Mirrors an external text-edit selection (anchor = secondary, focus = primary).
    pub fn sync_selection(&mut self, anchor: usize, focus: usize) {
        self.editor.select(&self.input, anchor, focus);
    }

    pub fn selection(&self) -> Option<(usize, usize)> {
        self.editor.selection()
    }

    pub fn reset_editor(&mut self) {
        self.editor = ExpressionEditor::at_end(&self.input);
    }

    pub fn set_table_rows(&mut self, rows: usize) {
        self.table_rows = clamp_table_rows(rows);
    }

    pub fn adjust_table_rows(&mut self, delta: i32) {
        let rows = if delta >= 0 {
            self.table_rows.saturating_add(delta as usize)
        } else {
            self.table_rows
                .saturating_sub(delta.unsigned_abs() as usize)
        };
        self.set_table_rows(rows);
    }

    pub fn set_trace_fraction(&mut self, fraction: f64) {
        self.trace = Some(TraceCursor::at_fraction(fraction));
    }

    pub fn set_trace_point(&mut self, x_fraction: f64, y_fraction: f64) {
        self.trace = Some(TraceCursor::at_point(x_fraction, y_fraction));
    }

    pub fn move_trace(&mut self, steps: i32) {
        let cursor = self
            .trace
            .get_or_insert_with(|| TraceCursor::at_fraction(0.5));
        cursor.nudge(steps);
    }

    pub fn move_trace_2d(&mut self, x_steps: i32, y_steps: i32, fine: bool) {
        let cursor = self
            .trace
            .get_or_insert_with(|| TraceCursor::at_point(0.5, 0.5));
        cursor.nudge_2d(x_steps, y_steps, fine);
    }

    pub fn toggle_trace(&mut self) {
        self.tracing = !self.tracing;
        if self.tracing {
            self.trace
                .get_or_insert_with(|| TraceCursor::at_point(0.5, 0.5));
        } else {
            self.trace = None;
        }
    }

    pub fn exit_trace(&mut self) {
        self.tracing = false;
        self.trace = None;
    }

    pub fn trace_result(&self, graph: &Graphing) -> Option<TraceResult> {
        let cursor = self.trace?;
        let bounds = self.resolved_y_bounds(graph);
        Some(cursor.trace_nearest(graph, &self.viewport, bounds))
    }

    pub fn row_errors(&self) -> &[Option<String>] {
        self.drafts.errors()
    }

    pub fn row_expressions(&self) -> &[String] {
        self.drafts.expressions()
    }

    pub fn active_row(&self) -> usize {
        self.drafts.active()
    }

    pub fn sync(&mut self, graph: &Graphing) {
        self.drafts.load(graph);
        self.input = graph.expression().to_string();
        self.error = None;
        self.reset_editor();
    }

    pub fn apply_input(&mut self, graph: &mut Graphing) {
        self.editor.sync(&self.input);
        self.error = self.drafts.apply(graph, &self.input);
    }

    pub fn apply_key(&mut self, graph: &mut Graphing, action: GraphKeyAction) {
        edit_expression_at(&mut self.input, action, &mut self.editor);
        self.apply_input(graph);
    }

    pub fn edit_row(&mut self, graph: &mut Graphing, index: usize, input: &str) -> Option<String> {
        let error = self.drafts.apply_row(graph, index, input);
        if index == self.drafts.active() {
            self.input = input.to_string();
            self.error = error.clone();
        }
        error
    }

    pub fn focus_row(&mut self, graph: &mut Graphing, index: usize) -> bool {
        if !self.drafts.focus(graph, index) {
            return false;
        }
        self.input = self.drafts.active_input().to_string();
        self.error = self.drafts.active_error();
        self.reset_editor();
        true
    }

    pub fn add_equation(&mut self, graph: &mut Graphing) {
        if self.drafts.add(graph, "") {
            self.load_active();
        }
    }

    pub fn select_equation(&mut self, graph: &mut Graphing, index: usize) {
        let error = self.error.clone();
        if self.drafts.select(graph, index, &self.input, error) {
            self.load_active();
        }
    }

    pub fn remove_equation(&mut self, graph: &mut Graphing, index: usize) {
        let error = self.error.clone();
        if self.drafts.remove(graph, index, &self.input, error) {
            self.load_active();
        }
    }

    pub fn set_angle_unit(&mut self, graph: &mut Graphing, unit: AngleUnit) {
        graph.set_angle_unit(unit);
    }

    pub fn cycle_plot_theme(&mut self, graph: &mut Graphing) {
        graph.cycle_plot_theme();
    }

    pub fn cycle_line_thickness(&mut self, graph: &mut Graphing) {
        graph.cycle_line_thickness();
    }

    fn load_active(&mut self) {
        self.input = self.drafts.active_input().to_string();
        self.error = self.drafts.active_error();
        self.reset_editor();
    }
}

impl Default for GraphingUi {
    fn default() -> Self {
        Self::new(&Graphing::new())
    }
}
