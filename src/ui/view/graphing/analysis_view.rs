use eframe::egui;

use crate::calc::Graphing;
use crate::calc::graphing::{
    AnalysisPoint, FunctionAnalysis, Interval, Monotonicity, ObliqueAsymptote, Parity,
    format_coordinate,
};
use crate::i18n::{graphing_error_message_label, graphing_text};
use crate::ui::theme::Theme;
use crate::ui::view::active_language;

use super::GraphingUi;
use super::render::icon_button;

const BUTTON_SIZE: egui::Vec2 = egui::vec2(26.0, 24.0);

pub(super) fn analysis_overlay(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    graph: &Graphing,
    state: &mut GraphingUi,
    theme: &Theme,
) {
    if rect.width() <= 1.0 || rect.height() <= 1.0 {
        return;
    }
    let Some(index) = state.analysis_overlay else {
        return;
    };
    let language = active_language(ui.ctx());
    let analysis = state.cached_analysis(graph, index);
    let expression = graph.equation(index).unwrap_or_default().to_string();
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::ZERO, theme.background);
    let mut close_requested = false;
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .id_salt("graph-analysis-overlay")
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    child.spacing_mut().item_spacing = egui::vec2(4.0, 3.0);
    child.horizontal(|ui| {
        let back_label = graphing_text(language, "Back");
        if icon_button(ui, "←", back_label, theme, BUTTON_SIZE) {
            close_requested = true;
        }
        ui.label(
            egui::RichText::new(graphing_text(language, "Analysis"))
                .size(13.0)
                .strong()
                .color(theme.key_text),
        );
        ui.label(
            egui::RichText::new(format!("f{}", index + 1))
                .size(11.0)
                .color(theme.expression_text),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let close_label = graphing_text(language, "Close analysis");
            if icon_button(ui, "×", close_label, theme, BUTTON_SIZE) {
                close_requested = true;
            }
        });
    });
    ui.label(
        egui::RichText::new(&expression)
            .size(11.0)
            .color(theme.expression_text),
    );
    if expression.trim().is_empty() {
        ui.label(
            egui::RichText::new(graphing_text(language, "No equation selected"))
                .size(11.0)
                .color(theme.disabled_text),
        );
        if close_requested || child.input(|input| input.key_pressed(egui::Key::Escape)) {
            state.close_analysis();
        }
        return;
    }
    if let Some(error) = &state.error {
        ui.label(
            egui::RichText::new(graphing_error_message_label(
                language,
                "Invalid expression",
                error,
            ))
            .size(10.0)
            .color(ui.visuals().error_fg_color),
        );
    }
    let Some(analysis) = analysis else {
        ui.label(
            egui::RichText::new(graphing_text(language, "No equation selected"))
                .size(11.0)
                .color(theme.disabled_text),
        );
        if close_requested || ui.input(|input| input.key_pressed(egui::Key::Escape)) {
            state.close_analysis();
        }
        return;
    };
    let scroll_id =
        crate::ui::view::widgets::scroll_session_id(child.ctx(), "graph-analysis-scroll");
    egui::ScrollArea::vertical()
        .id_salt(scroll_id)
        .show(&mut child, |ui| {
            analysis_rows(ui, theme, language, state, &analysis);
        });
    if close_requested || child.input(|input| input.key_pressed(egui::Key::Escape)) {
        state.close_analysis();
    }
}

fn analysis_rows(
    ui: &mut egui::Ui,
    theme: &Theme,
    language: crate::i18n::Language,
    state: &GraphingUi,
    analysis: &FunctionAnalysis,
) {
    if let Some(error) = &analysis.error {
        row(
            ui,
            theme,
            graphing_text(language, "Error"),
            graphing_error_message_label(language, "Invalid expression", error),
        );
    }
    if analysis.implicit {
        row(
            ui,
            theme,
            graphing_text(language, "Curve"),
            graphing_text(language, "Implicit curve sampled from contour").to_string(),
        );
    }
    let domain = if analysis.domain.len() == 1
        && analysis.domain[0].min <= state.viewport.x_min() + 1e-6
        && analysis.domain[0].max >= state.viewport.x_max() - 1e-6
    {
        graphing_text(language, "All real numbers").to_string()
    } else {
        format_intervals(&analysis.domain)
    };
    row(ui, theme, graphing_text(language, "Domain"), domain);
    let range = analysis
        .range
        .map(|(min, max)| format!("[{}, {}]", format_coordinate(min), format_coordinate(max)))
        .unwrap_or_else(|| "—".to_string());
    row(ui, theme, graphing_text(language, "Range"), range);
    if let Some(op) = analysis.comparison {
        row(
            ui,
            theme,
            graphing_text(language, "Inequality"),
            op.label().to_string(),
        );
        row(
            ui,
            theme,
            graphing_text(language, "True for"),
            format_intervals(&analysis.comparison_intervals),
        );
    } else {
        row(
            ui,
            theme,
            graphing_text(language, "x-intercepts"),
            zero_summary(&analysis.zeros),
        );
        let y_intercepts = if analysis.y_intercepts.is_empty() {
            zero_summary(&[])
        } else {
            zero_summary(&analysis.y_intercepts)
        };
        row(
            ui,
            theme,
            graphing_text(language, "y-intercepts"),
            y_intercepts,
        );
    }
    row(
        ui,
        theme,
        graphing_text(language, "min"),
        analysis
            .sampled_min
            .map(format_coordinate)
            .unwrap_or_else(|| "—".to_string()),
    );
    row(
        ui,
        theme,
        graphing_text(language, "max"),
        analysis
            .sampled_max
            .map(format_coordinate)
            .unwrap_or_else(|| "—".to_string()),
    );
    if !analysis.minima.is_empty() {
        row(
            ui,
            theme,
            graphing_text(language, "Local minima"),
            format_points(&analysis.minima),
        );
    }
    if !analysis.maxima.is_empty() {
        row(
            ui,
            theme,
            graphing_text(language, "Local maxima"),
            format_points(&analysis.maxima),
        );
    }
    if !analysis.inflection_points.is_empty() {
        row(
            ui,
            theme,
            graphing_text(language, "Inflection points"),
            format_points(&analysis.inflection_points),
        );
    }
    if !analysis.vertical_asymptotes.is_empty() {
        let values: Vec<String> = analysis
            .vertical_asymptotes
            .iter()
            .map(|x| format!("x = {}", format_coordinate(*x)))
            .collect();
        row(
            ui,
            theme,
            graphing_text(language, "Vertical asymptotes"),
            values.join(", "),
        );
    }
    if !analysis.horizontal_asymptotes.is_empty() {
        let values: Vec<String> = analysis
            .horizontal_asymptotes
            .iter()
            .map(|y| format!("y = {}", format_coordinate(*y)))
            .collect();
        row(
            ui,
            theme,
            graphing_text(language, "Horizontal asymptotes"),
            values.join(", "),
        );
    }
    if !analysis.oblique_asymptotes.is_empty() {
        let values: Vec<String> = analysis
            .oblique_asymptotes
            .iter()
            .map(|line| format_oblique(*line))
            .collect();
        row(
            ui,
            theme,
            graphing_text(language, "Oblique asymptotes"),
            values.join(", "),
        );
    }
    if analysis.comparison.is_none() && !analysis.implicit {
        let parity = match analysis.parity {
            Parity::Even => graphing_text(language, "Even"),
            Parity::Odd => graphing_text(language, "Odd"),
            Parity::Neither => graphing_text(language, "Neither"),
            Parity::Unknown => graphing_text(language, "Unknown"),
        };
        row(
            ui,
            theme,
            graphing_text(language, "Parity"),
            parity.to_string(),
        );
        let period = analysis
            .period
            .map(format_coordinate)
            .unwrap_or_else(|| "—".to_string());
        row(ui, theme, graphing_text(language, "Period"), period);
    }
    if !analysis.monotonic.is_empty() {
        row(
            ui,
            theme,
            graphing_text(language, "Monotonicity"),
            format_monotonic(&analysis.monotonic),
        );
    }
    row(
        ui,
        theme,
        graphing_text(language, "undefined"),
        analysis.undefined_count.to_string(),
    );
}

fn row(ui: &mut egui::Ui, theme: &Theme, label: &str, value: String) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(4.0, 0.0);
        ui.label(
            egui::RichText::new(format!("{label}:"))
                .size(10.5)
                .strong()
                .color(theme.key_text),
        );
        ui.label(
            egui::RichText::new(value)
                .size(10.5)
                .color(theme.expression_text),
        );
    });
}

pub(super) fn zero_summary(zeros: &[f64]) -> String {
    match zeros.len() {
        0 => "—".to_string(),
        1 => format_coordinate(zeros[0]),
        _ => {
            let shown: Vec<String> = zeros
                .iter()
                .take(3)
                .map(|value| format_coordinate(*value))
                .collect();
            if zeros.len() > 3 {
                format!("{}, …", shown.join(", "))
            } else {
                shown.join(", ")
            }
        }
    }
}

fn format_points(points: &[AnalysisPoint]) -> String {
    let shown: Vec<String> = points
        .iter()
        .take(4)
        .map(|point| {
            format!(
                "({}, {})",
                format_coordinate(point.x),
                format_coordinate(point.y)
            )
        })
        .collect();
    if points.len() > 4 {
        format!("{}, …", shown.join(", "))
    } else {
        shown.join(", ")
    }
}

fn format_intervals(intervals: &[Interval]) -> String {
    if intervals.is_empty() {
        return "—".to_string();
    }
    intervals
        .iter()
        .take(6)
        .map(|interval| {
            format!(
                "[{}, {}]",
                format_coordinate(interval.min),
                format_coordinate(interval.max)
            )
        })
        .collect::<Vec<_>>()
        .join(" ∪ ")
}

fn format_oblique(line: ObliqueAsymptote) -> String {
    let slope = format_coordinate(line.slope);
    let intercept = line.intercept;
    let intercept_part = if intercept.abs() < 1e-6 {
        String::new()
    } else if intercept > 0.0 {
        format!(" + {}", format_coordinate(intercept))
    } else {
        format!(" - {}", format_coordinate(intercept.abs()))
    };
    format!("y = {slope}x{intercept_part}")
}

fn format_monotonic(intervals: &[crate::calc::graphing::MonotonicInterval]) -> String {
    intervals
        .iter()
        .take(6)
        .map(|interval| {
            let arrow = match interval.direction {
                Monotonicity::Increasing => "↑",
                Monotonicity::Decreasing => "↓",
                Monotonicity::Constant => "→",
            };
            format!(
                "{arrow} [{}, {}]",
                format_coordinate(interval.start),
                format_coordinate(interval.end)
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}
