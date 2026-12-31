use eframe::egui;

use crate::ui::theme::Theme;
use crate::ui::view::BUTTON_CORNER_RADIUS;

pub(in crate::ui::view) fn paint_focus_ring(
    painter: &egui::Painter,
    response: &egui::Response,
    rect: egui::Rect,
    theme: &Theme,
) {
    if response.has_focus() || response.highlighted() {
        painter.rect_stroke(
            rect.shrink(1.0),
            egui::CornerRadius::same(BUTTON_CORNER_RADIUS),
            egui::Stroke::new(2.0, theme.accent),
            egui::StrokeKind::Inside,
        );
    }
}

pub(super) fn display_accessible_label(text: &str, expression: &str) -> String {
    let value = text.trim();
    let expression = expression.trim();
    match (expression.is_empty(), value.is_empty()) {
        (true, true) => "Display".to_owned(),
        (true, false) => format!("Display: {value}"),
        (false, true) => format!("Display: {expression}"),
        (false, false) => format!("Display: {expression} = {value}"),
    }
}

pub(super) fn history_entry_accessible_label(expression: &str, result: &str) -> String {
    format!("Recall {expression} = {result}")
}

pub(super) fn memory_accessible_label(label: &str) -> &'static str {
    match label {
        "MC" => "Memory clear",
        "MR" => "Memory recall",
        "M+" => "Memory add",
        "M-" => "Memory subtract",
        "MS" => "Memory store",
        _ => "Memory",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_label_includes_expression_and_value() {
        assert_eq!(
            display_accessible_label("42", "6 * 7"),
            "Display: 6 * 7 = 42"
        );
        assert_eq!(display_accessible_label("7", "  "), "Display: 7");
        assert_eq!(display_accessible_label(" ", "5 +"), "Display: 5 +");
        assert_eq!(display_accessible_label(" ", ""), "Display");
    }

    #[test]
    fn history_entry_label_announces_recall_action() {
        assert_eq!(
            history_entry_accessible_label("2 + 2", "4"),
            "Recall 2 + 2 = 4"
        );
    }

    #[test]
    fn memory_labels_name_each_action() {
        assert_eq!(memory_accessible_label("MC"), "Memory clear");
        assert_eq!(memory_accessible_label("MR"), "Memory recall");
        assert_eq!(memory_accessible_label("M+"), "Memory add");
        assert_eq!(memory_accessible_label("M-"), "Memory subtract");
        assert_eq!(memory_accessible_label("MS"), "Memory store");
    }
}
