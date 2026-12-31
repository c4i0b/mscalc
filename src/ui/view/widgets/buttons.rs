use eframe::egui;

use crate::ui::theme::Theme;
use crate::ui::view::{
    BACKSPACE_LABEL, BUTTON_CORNER_RADIUS, ButtonKind, ButtonSpec, button_colors,
    button_font_size_for,
};

use super::accessibility::paint_focus_ring;

pub(super) fn button_label_font_for(kind: ButtonKind, size: egui::Vec2) -> egui::FontId {
    egui::FontId::proportional(button_font_size_for(kind, size))
}

pub(super) fn accessible_button_label(label: &str) -> &str {
    match label {
        BACKSPACE_LABEL => "Backspace",
        "√" => "Square root",
        other => other,
    }
}

pub(in crate::ui::view) fn label_button(
    ui: &mut egui::Ui,
    label: &str,
    kind: ButtonKind,
    theme: &Theme,
    size: egui::Vec2,
    enabled: bool,
) -> bool {
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let colors = button_colors(theme, kind);
    let active = enabled && response.is_pointer_button_down_on();
    let fill = if active || (enabled && response.hovered()) {
        colors.hover
    } else {
        colors.background
    };
    let text_color = if enabled {
        colors.text
    } else {
        colors.text.gamma_multiply(0.4)
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(BUTTON_CORNER_RADIUS),
        fill,
        egui::Stroke::new(1.0, theme.border),
        egui::StrokeKind::Inside,
    );
    if label == BACKSPACE_LABEL {
        paint_backspace_icon(painter, rect.center(), text_color);
    } else if label == "√" {
        paint_sqrt_x_icon(painter, rect.center(), text_color);
    } else {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            button_label_font_for(kind, size),
            text_color,
        );
    }
    paint_focus_ring(painter, &response, rect, theme);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, enabled, accessible_button_label(label))
    });
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    enabled && response.clicked()
}

pub(super) fn key_button(
    ui: &mut egui::Ui,
    spec: ButtonSpec,
    theme: &Theme,
    size: egui::Vec2,
    enabled: bool,
) -> bool {
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let colors = button_colors(theme, spec.kind);
    let active = enabled && response.is_pointer_button_down_on();
    let fill = if active || (enabled && response.hovered()) {
        colors.hover
    } else {
        colors.background
    };
    let text_color = if enabled {
        colors.text
    } else {
        colors.text.gamma_multiply(0.4)
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(BUTTON_CORNER_RADIUS),
        fill,
        egui::Stroke::new(1.0, theme.border),
        egui::StrokeKind::Inside,
    );
    if spec.label == BACKSPACE_LABEL {
        paint_backspace_icon(painter, rect.center(), text_color);
    } else if spec.label == "√" {
        paint_sqrt_x_icon(painter, rect.center(), text_color);
    } else {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            spec.label,
            button_label_font_for(spec.kind, size),
            text_color,
        );
    }
    paint_focus_ring(painter, &response, rect, theme);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Button,
            enabled,
            accessible_button_label(spec.label),
        )
    });
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    enabled && response.clicked()
}

fn paint_sqrt_x_icon(painter: &egui::Painter, center: egui::Pos2, color: egui::Color32) {
    let stroke = egui::Stroke::new(1.4, color);
    let cx = center.x;
    let cy = center.y;
    painter.add(egui::Shape::line(
        vec![
            egui::pos2(cx - 6.06, cy + 2.51),
            egui::pos2(cx - 2.83, cy + 6.98),
            egui::pos2(cx - 0.65, cy - 4.24),
            egui::pos2(cx + 7.5, cy - 4.24),
        ],
        stroke,
    ));
    painter.text(
        egui::pos2(cx - 6.06, cy - 3.15),
        egui::Align2::CENTER_CENTER,
        "2",
        egui::FontId::proportional(10.5),
        color,
    );
    painter.text(
        egui::pos2(cx + 4.2, cy + 2.51),
        egui::Align2::CENTER_CENTER,
        "x",
        egui::FontId::proportional(10.5),
        color,
    );
}

fn paint_backspace_icon(painter: &egui::Painter, center: egui::Pos2, color: egui::Color32) {
    let width = 18.0;
    let height = 14.0;
    let left = center.x - width / 2.0;
    let right = center.x + width / 2.0;
    let top = center.y - height / 2.0;
    let bottom = center.y + height / 2.0;
    let shoulder = left + height * 0.55;
    let stroke = egui::Stroke::new(1.5, color);
    painter.add(egui::Shape::closed_line(
        vec![
            egui::pos2(left, center.y),
            egui::pos2(shoulder, top),
            egui::pos2(right, top),
            egui::pos2(right, bottom),
            egui::pos2(shoulder, bottom),
        ],
        stroke,
    ));
    let cross_center = egui::pos2(center.x + width * 0.08, center.y);
    let arm = 3.0;
    painter.line_segment(
        [
            egui::pos2(cross_center.x - arm, cross_center.y - arm),
            egui::pos2(cross_center.x + arm, cross_center.y + arm),
        ],
        stroke,
    );
    painter.line_segment(
        [
            egui::pos2(cross_center.x - arm, cross_center.y + arm),
            egui::pos2(cross_center.x + arm, cross_center.y - arm),
        ],
        stroke,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_buttons_have_spoken_labels() {
        assert_eq!(accessible_button_label(BACKSPACE_LABEL), "Backspace");
        assert_eq!(accessible_button_label("√"), "Square root");
        assert_eq!(accessible_button_label("7"), "7");
        assert_eq!(accessible_button_label("Equals"), "Equals");
    }

    #[test]
    fn keypad_labels_use_regular_family_with_adaptive_sizes() {
        for kind in [
            ButtonKind::Key,
            ButtonKind::Function,
            ButtonKind::Operator,
            ButtonKind::Accent,
        ] {
            let medium = button_label_font_for(kind, egui::vec2(86.0, 55.0));
            let small = button_label_font_for(kind, egui::vec2(76.0, 41.0));
            let large = button_label_font_for(kind, egui::vec2(120.0, 110.0));
            assert_eq!(medium.family, egui::FontFamily::Proportional);
            assert_eq!(
                medium,
                egui::FontId::proportional(crate::ui::view::button_font_size(kind))
            );
            assert!(medium.size > small.size);
            assert!(large.size > medium.size);
        }
    }

    #[test]
    fn key_button_is_keyboard_focusable_and_activates_with_enter() {
        let ctx = egui::Context::default();
        let theme = Theme::light();
        let spec = ButtonSpec {
            label: "7",
            action: crate::calc::Action::Digit(7),
            kind: ButtonKind::Key,
        };
        let mut activated = false;
        let frame = |events, activated: &mut bool| {
            let input = egui::RawInput {
                events,
                ..egui::RawInput::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                if key_button(ui, spec, &theme, egui::vec2(80.0, 50.0), true) {
                    *activated = true;
                }
            });
            output.textures_delta.clear();
        };
        frame(Vec::new(), &mut activated);
        frame(vec![key_event(egui::Key::Tab)], &mut activated);
        frame(vec![key_event(egui::Key::Enter)], &mut activated);
        assert!(activated, "Enter should activate the focused key");
    }

    fn key_event(key: egui::Key) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }
}
