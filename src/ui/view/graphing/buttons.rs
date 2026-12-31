use eframe::egui;

use crate::ui::fonts;
use crate::ui::theme::Theme;
use crate::ui::view::BUTTON_CORNER_RADIUS;
use crate::ui::view::widgets::paint_focus_ring;

const CONTROL_FONT_SIZE: f32 = 12.0;
const CHEVRON_HALF_WIDTH: f32 = 3.5;
const CHEVRON_HALF_HEIGHT: f32 = 1.5;
const RESET_RADIUS: f32 = 5.0;
const RESET_GAP: f32 = 0.85;
const RESET_SEGMENTS: usize = 24;
const RESET_TIP_ANGLE: f32 = -2.35;

fn polar(center: egui::Pos2, radius: f32, angle: f32) -> egui::Pos2 {
    egui::pos2(
        center.x + radius * angle.cos(),
        center.y + radius * angle.sin(),
    )
}

pub(super) fn chevron_points(center: egui::Pos2) -> [egui::Pos2; 3] {
    [
        egui::pos2(
            center.x - CHEVRON_HALF_WIDTH,
            center.y - CHEVRON_HALF_HEIGHT,
        ),
        egui::pos2(center.x, center.y + CHEVRON_HALF_HEIGHT),
        egui::pos2(
            center.x + CHEVRON_HALF_WIDTH,
            center.y - CHEVRON_HALF_HEIGHT,
        ),
    ]
}

fn paint_chevron_down(painter: &egui::Painter, center: egui::Pos2, color: egui::Color32) {
    let stroke = egui::Stroke::new(1.5, color);
    painter.add(egui::Shape::line(chevron_points(center).to_vec(), stroke));
}

fn reset_icon_geometry(center: egui::Pos2) -> (Vec<egui::Pos2>, [egui::Pos2; 3]) {
    let span = std::f32::consts::TAU - RESET_GAP;
    let start = RESET_TIP_ANGLE + span;
    let mut arc = Vec::with_capacity(RESET_SEGMENTS + 1);
    for step in 0..=RESET_SEGMENTS {
        let t = step as f32 / RESET_SEGMENTS as f32;
        arc.push(polar(center, RESET_RADIUS, start - span * t));
    }
    let tip = polar(center, RESET_RADIUS, RESET_TIP_ANGLE);
    let tangent = egui::vec2(RESET_TIP_ANGLE.sin(), -RESET_TIP_ANGLE.cos());
    let radial = egui::vec2(RESET_TIP_ANGLE.cos(), RESET_TIP_ANGLE.sin());
    let base = tip - tangent * 3.4;
    let arrow = [tip, base + radial * 2.0, base - radial * 2.0];
    (arc, arrow)
}

pub(super) fn paint_reset_icon(painter: &egui::Painter, center: egui::Pos2, color: egui::Color32) {
    let (arc, arrow) = reset_icon_geometry(center);
    let stroke = egui::Stroke::new(1.5, color);
    painter.add(egui::Shape::line(arc, stroke));
    painter.add(egui::Shape::convex_polygon(
        arrow.to_vec(),
        color,
        egui::Stroke::NONE,
    ));
}

pub(super) fn paint_share_icon(painter: &egui::Painter, center: egui::Pos2, color: egui::Color32) {
    let stroke = egui::Stroke::new(1.4, color);
    let tray = vec![
        egui::pos2(center.x - 5.0, center.y - 1.0),
        egui::pos2(center.x - 5.0, center.y + 4.5),
        egui::pos2(center.x + 5.0, center.y + 4.5),
        egui::pos2(center.x + 5.0, center.y - 1.0),
    ];
    painter.add(egui::Shape::line(tray, stroke));
    painter.add(egui::Shape::line_segment(
        [
            egui::pos2(center.x, center.y + 1.5),
            egui::pos2(center.x, center.y - 5.0),
        ],
        stroke,
    ));
    painter.add(egui::Shape::line(
        vec![
            egui::pos2(center.x - 3.0, center.y - 2.2),
            egui::pos2(center.x, center.y - 5.2),
            egui::pos2(center.x + 3.0, center.y - 2.2),
        ],
        stroke,
    ));
}

pub(super) fn paint_gear_icon(painter: &egui::Painter, center: egui::Pos2, color: egui::Color32) {
    let stroke = egui::Stroke::new(1.4, color);
    painter.circle_stroke(center, 4.2, stroke);
    painter.circle_stroke(center, 1.5, stroke);
    for index in 0..8 {
        let angle = index as f32 * std::f32::consts::TAU / 8.0;
        let direction = egui::vec2(angle.cos(), angle.sin());
        painter.line_segment([center + direction * 4.2, center + direction * 6.4], stroke);
    }
}

pub(super) fn paint_trace_icon(painter: &egui::Painter, center: egui::Pos2, color: egui::Color32) {
    let stroke = egui::Stroke::new(1.4, color);
    let points = [
        egui::pos2(center.x - 6.0, center.y + 3.5),
        egui::pos2(center.x - 2.0, center.y - 1.5),
        egui::pos2(center.x + 1.5, center.y + 1.5),
        egui::pos2(center.x + 6.0, center.y - 4.0),
    ];
    painter.add(egui::Shape::line(points.to_vec(), stroke));
    for point in [points[1], points[3]] {
        painter.circle_filled(point, 1.5, color);
    }
}

pub(super) fn paint_copy_icon(
    painter: &egui::Painter,
    center: egui::Pos2,
    color: egui::Color32,
    background: egui::Color32,
) {
    let stroke = egui::Stroke::new(1.4, color);
    let back = egui::Rect::from_min_size(
        egui::pos2(center.x - 6.0, center.y - 6.0),
        egui::vec2(8.0, 8.0),
    );
    let front = egui::Rect::from_min_size(
        egui::pos2(center.x - 2.0, center.y - 2.0),
        egui::vec2(8.0, 8.0),
    );
    painter.rect_stroke(
        back,
        egui::CornerRadius::same(1),
        stroke,
        egui::StrokeKind::Inside,
    );
    painter.rect_filled(front.expand(1.0), egui::CornerRadius::same(2), background);
    painter.rect_stroke(
        front,
        egui::CornerRadius::same(1),
        stroke,
        egui::StrokeKind::Inside,
    );
}

pub(super) fn paint_table_icon(painter: &egui::Painter, center: egui::Pos2, color: egui::Color32) {
    let stroke = egui::Stroke::new(1.3, color);
    let rect = egui::Rect::from_center_size(center, egui::vec2(13.0, 11.0));
    painter.rect_stroke(
        rect,
        egui::CornerRadius::same(1),
        stroke,
        egui::StrokeKind::Inside,
    );
    painter.line_segment(
        [
            egui::pos2(rect.left(), center.y),
            egui::pos2(rect.right(), center.y),
        ],
        stroke,
    );
    painter.line_segment(
        [
            egui::pos2(center.x, rect.top()),
            egui::pos2(center.x, rect.bottom()),
        ],
        stroke,
    );
}

pub(super) fn paint_zoom_icon(
    painter: &egui::Painter,
    center: egui::Pos2,
    color: egui::Color32,
    plus: bool,
) {
    let stroke = egui::Stroke::new(1.4, color);
    let lens = egui::pos2(center.x - 1.5, center.y - 1.5);
    painter.circle_stroke(lens, 4.2, stroke);
    painter.line_segment(
        [
            egui::pos2(lens.x + 3.0, lens.y + 3.0),
            egui::pos2(center.x + 6.0, center.y + 6.0),
        ],
        stroke,
    );
    painter.line_segment(
        [
            egui::pos2(lens.x - 2.2, lens.y),
            egui::pos2(lens.x + 2.2, lens.y),
        ],
        stroke,
    );
    if plus {
        painter.line_segment(
            [
                egui::pos2(lens.x, lens.y - 2.2),
                egui::pos2(lens.x, lens.y + 2.2),
            ],
            stroke,
        );
    }
}

enum ControlContent<'a> {
    Text(&'a str),
}

fn control_button(
    ui: &mut egui::Ui,
    content: ControlContent<'_>,
    accessible: &str,
    theme: &Theme,
    size: egui::Vec2,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let hovered = response.hovered() || response.is_pointer_button_down_on();
    let fill = if hovered {
        theme.function_key_hover
    } else {
        theme.function_key_background
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(BUTTON_CORNER_RADIUS),
        fill,
        egui::Stroke::new(1.0, theme.border),
        egui::StrokeKind::Inside,
    );
    match content {
        ControlContent::Text(glyph) => {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                glyph,
                fonts::semibold(CONTROL_FONT_SIZE),
                theme.function_key_text,
            );
        }
    }
    paint_focus_ring(painter, &response, rect, theme);
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), accessible));
    let response = response.on_hover_text(accessible);
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

pub(super) fn icon_button(
    ui: &mut egui::Ui,
    glyph: &str,
    accessible: &str,
    theme: &Theme,
    size: egui::Vec2,
) -> bool {
    control_button(ui, ControlContent::Text(glyph), accessible, theme, size)
}

pub(super) fn menu_trigger_button(
    ui: &mut egui::Ui,
    label: &str,
    accessible: &str,
    open: bool,
    theme: &Theme,
    size: egui::Vec2,
) -> (bool, egui::Rect) {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let hovered = response.hovered() || response.is_pointer_button_down_on();
    let fill = if open || hovered {
        theme.function_key_hover
    } else {
        theme.function_key_background
    };
    let border = if open { theme.accent } else { theme.border };
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(BUTTON_CORNER_RADIUS),
        fill,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    painter.text(
        egui::pos2(rect.left() + 6.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        fonts::semibold(11.0),
        theme.function_key_text,
    );
    paint_chevron_down(
        painter,
        egui::pos2(rect.right() - 9.0, rect.center().y),
        theme.function_key_text,
    );
    paint_focus_ring(painter, &response, rect, theme);
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), accessible));
    ui.ctx()
        .accesskit_node_builder(response.id, |node| node.set_expanded(open));
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    (response.clicked(), rect)
}

pub(super) fn menu_item(ui: &mut egui::Ui, label: &str, theme: &Theme, width: f32) -> bool {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 26.0), egui::Sense::click());
    let hovered = response.hovered() || response.is_pointer_button_down_on();
    let fill = if hovered {
        theme.function_key_hover
    } else {
        theme.function_key_background
    };
    let painter = ui.painter().clone();
    painter.rect_filled(rect, egui::CornerRadius::same(BUTTON_CORNER_RADIUS), fill);
    painter.text(
        egui::pos2(rect.left() + 8.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        fonts::semibold(12.0),
        theme.key_text,
    );
    paint_focus_ring(&painter, &response, rect, theme);
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::MenuItem, ui.is_enabled(), label));
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chevron_is_centered_and_symmetric() {
        let center = egui::pos2(100.0, 50.0);
        let [left, tip, right] = chevron_points(center);
        assert!((left.x + right.x - center.x * 2.0).abs() < 0.001);
        assert!((left.y - right.y).abs() < 0.001);
        assert!(tip.y > left.y);
        assert!((tip.x - center.x).abs() < 0.001);
        let hit = egui::Rect::from_center_size(center, egui::vec2(20.0, 20.0));
        for point in [left, tip, right] {
            assert!(hit.contains(point));
        }
    }

    #[test]
    fn reset_icon_stays_inside_hit_area_and_has_arrowhead() {
        let center = egui::pos2(100.0, 50.0);
        let (arc, arrow) = reset_icon_geometry(center);
        let hit = egui::Rect::from_center_size(center, egui::vec2(20.0, 20.0));
        for point in arc.iter().chain(arrow.iter()) {
            assert!(hit.contains(*point), "{point:?} outside {hit:?}");
        }
        assert!(arc.len() > 8);
        assert!((arrow[0] - *arc.last().unwrap()).length() < 0.001);
    }
}
