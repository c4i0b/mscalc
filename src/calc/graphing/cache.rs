use super::analysis::{self, ANALYSIS_SAMPLES, FunctionAnalysis};
use super::plot::{PLOT_SAMPLES, auto_y_range_from_samples};
use super::scene::{PlotOp, PlotScene, build_plot_scene_parts};
use super::{Graphing, Viewport, YRange};
use crate::calc::AngleUnit;

#[derive(Debug, Clone, PartialEq)]
struct CacheKey {
    expressions: Vec<String>,
    angle_unit: AngleUnit,
    visible: Vec<bool>,
    x_min: f64,
    x_max: f64,
    y_range: YRange,
}

impl CacheKey {
    fn capture(graph: &Graphing, viewport: Viewport) -> Self {
        Self {
            expressions: (0..graph.equation_count())
                .map(|index| graph.equation(index).unwrap_or_default().to_string())
                .collect(),
            angle_unit: graph.angle_unit(),
            visible: (0..graph.equation_count())
                .map(|index| graph.is_equation_visible(index))
                .collect(),
            x_min: viewport.x_min(),
            x_max: viewport.x_max(),
            y_range: viewport.y_range(),
        }
    }

    fn matches(&self, graph: &Graphing, viewport: Viewport) -> bool {
        self.angle_unit == graph.angle_unit()
            && self.x_min == viewport.x_min()
            && self.x_max == viewport.x_max()
            && self.y_range == viewport.y_range()
            && self.expressions.len() == graph.equation_count()
            && self.visible.len() == graph.equation_count()
            && self
                .expressions
                .iter()
                .enumerate()
                .all(|(index, expression)| graph.equation(index) == Some(expression.as_str()))
            && self
                .visible
                .iter()
                .enumerate()
                .all(|(index, visible)| graph.is_equation_visible(index) == *visible)
    }
}

/// Caches x samples, automatic y bounds and per-equation analysis for the current
/// expressions, angle unit, visibility and horizontal viewport.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlotCache {
    key: Option<CacheKey>,
    samples: Vec<Vec<Option<(f64, f64)>>>,
    auto_y: Option<(f64, f64)>,
    analyses: Vec<Option<FunctionAnalysis>>,
    sample_recomputes: usize,
    analysis_recomputes: usize,
}

impl PlotCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn sync(&mut self, graph: &Graphing, viewport: Viewport) {
        if self
            .key
            .as_ref()
            .is_some_and(|key| key.matches(graph, viewport))
        {
            return;
        }
        let samples = graph.sample_all(viewport.x_min(), viewport.x_max(), PLOT_SAMPLES);
        let auto_y = auto_y_range_from_samples(graph, viewport, &samples);
        self.key = Some(CacheKey::capture(graph, viewport));
        self.samples = samples;
        self.auto_y = auto_y;
        self.analyses.clear();
        self.sample_recomputes += 1;
    }

    pub fn samples(&self) -> &[Vec<Option<(f64, f64)>>] {
        &self.samples
    }

    pub fn auto_y_range(&self) -> Option<(f64, f64)> {
        self.auto_y
    }

    /// Builds a plot scene from the cached samples and automatic y bounds.
    pub fn build_scene(&mut self, scene: PlotScene<'_>) -> Vec<PlotOp> {
        let graph = scene.graph;
        let viewport = scene.viewport;
        self.sync(graph, viewport);
        build_plot_scene_parts(scene, &self.samples, self.auto_y)
    }

    pub fn analysis_for(
        &mut self,
        graph: &Graphing,
        viewport: Viewport,
        index: usize,
    ) -> Option<&FunctionAnalysis> {
        if index >= graph.equation_count() {
            return None;
        }
        self.sync(graph, viewport);
        let needed = graph.equation_count();
        if self.analyses.len() < needed {
            self.analyses.resize_with(needed, || None);
        }
        if self.analyses.get(index).is_some_and(Option::is_some) {
            return self.analyses[index].as_ref();
        }
        let analysis = if graph.is_implicit(index) {
            analysis::analyze_implicit(graph, index, viewport)
        } else if self.samples.len() == ANALYSIS_SAMPLES {
            let xs = analysis::sample_positions(viewport, ANALYSIS_SAMPLES);
            let values: Vec<Option<f64>> = self.samples[index]
                .iter()
                .map(|point| point.map(|(_, y)| y))
                .collect();
            analysis::analyze_values(graph, index, viewport, &xs, &values)
        } else {
            analysis::analyze(graph, index, viewport).unwrap_or_default()
        };
        self.analyses[index] = Some(analysis);
        self.analysis_recomputes += 1;
        self.analyses[index].as_ref()
    }

    pub fn sample_recomputes(&self) -> usize {
        self.sample_recomputes
    }

    pub fn analysis_recomputes(&self) -> usize {
        self.analysis_recomputes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::graphing::analyze;

    fn graph(expression: &str) -> Graphing {
        let mut graph = Graphing::new();
        graph.set_expression(expression).unwrap();
        graph
    }

    #[test]
    fn cache_recomputes_only_when_expression_viewport_angle_or_visibility_changes() {
        let mut graph = graph("x^2 - 4");
        let viewport = Viewport::default();
        let mut cache = PlotCache::new();
        cache.sync(&graph, viewport);
        cache.sync(&graph, viewport);
        assert_eq!(cache.sample_recomputes(), 1);
        assert_eq!(cache.samples().len(), 1);
        assert!(cache.auto_y_range().is_some());
        let first = cache.analysis_for(&graph, viewport, 0).cloned().unwrap();
        let second = cache.analysis_for(&graph, viewport, 0).cloned().unwrap();
        assert_eq!(first, second);
        assert_eq!(cache.analysis_recomputes(), 1);

        let zoomed = Viewport::from_range(-2.0, 2.0).unwrap();
        cache.sync(&graph, zoomed);
        assert_eq!(cache.sample_recomputes(), 2);
        assert!(cache.analysis_for(&graph, zoomed, 0).is_some());
        assert_eq!(cache.analysis_recomputes(), 2);

        graph.set_expression("2x").unwrap();
        cache.sync(&graph, zoomed);
        assert_eq!(cache.sample_recomputes(), 3);

        graph.set_angle_unit(AngleUnit::Radians);
        cache.sync(&graph, zoomed);
        assert_eq!(cache.sample_recomputes(), 4);

        graph.toggle_equation_visibility(0);
        cache.sync(&graph, zoomed);
        assert_eq!(cache.sample_recomputes(), 5);

        let mut manual = zoomed;
        manual.set_y_manual(-3.0, 3.0);
        cache.sync(&graph, manual);
        assert_eq!(cache.sample_recomputes(), 6);
    }

    #[test]
    fn cached_analysis_matches_direct_analysis_for_explicit_and_implicit_equations() {
        let explicit = graph("x^2 - 4");
        let viewport = Viewport::default();
        let mut cache = PlotCache::new();
        let cached = cache.analysis_for(&explicit, viewport, 0).cloned().unwrap();
        assert_eq!(cached, analyze(&explicit, 0, viewport).unwrap());

        let mut circle = Graphing::new();
        circle.set_expression("x^2 + y^2 = 1").unwrap();
        let viewport = Viewport::from_ranges(-2.0, 2.0, -2.0, 2.0).unwrap();
        let cached = cache.analysis_for(&circle, viewport, 0).cloned().unwrap();
        assert!(cached.implicit);
        assert_eq!(cached, analyze(&circle, 0, viewport).unwrap());
        assert!(cache.analysis_for(&circle, viewport, 9).is_none());
    }

    #[test]
    fn repeated_frame_style_queries_do_not_resample_or_reanalyze() {
        let graph = graph("sin(x) + x^2");
        let viewport = Viewport::default();
        let mut cache = PlotCache::new();
        let started = std::time::Instant::now();
        for _ in 0..300 {
            cache.sync(&graph, viewport);
            assert!(cache.auto_y_range().is_some());
            let analysis = cache.analysis_for(&graph, viewport, 0).unwrap();
            assert!(!analysis.zeros.is_empty());
        }
        assert_eq!(cache.sample_recomputes(), 1);
        assert_eq!(cache.analysis_recomputes(), 1);
        assert!(
            started.elapsed().as_secs() < 5,
            "cached frame queries should stay fast"
        );
    }
}
