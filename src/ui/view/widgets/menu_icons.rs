use eframe::egui;

use crate::calc::UnitCategory;
use crate::ui::view::Mode;

pub(super) fn paint_mode_icon(
    painter: &egui::Painter,
    center: egui::Pos2,
    mode: Mode,
    color: egui::Color32,
) {
    let stroke = egui::Stroke::new(1.2, color);
    match mode {
        Mode::Standard => {
            let body = egui::Rect::from_center_size(center, egui::vec2(15.0, 14.0));
            painter.rect_stroke(
                body,
                egui::CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(body.left() + 2.0, body.top() + 2.0),
                    egui::vec2(11.0, 3.5),
                ),
                egui::CornerRadius::same(1),
                color,
            );
            for row in 0..2 {
                for col in 0..3 {
                    let p = egui::pos2(
                        body.left() + 3.0 + col as f32 * 4.2,
                        body.top() + 8.0 + row as f32 * 3.2,
                    );
                    painter.rect_filled(
                        egui::Rect::from_center_size(p, egui::vec2(2.0, 1.6)),
                        egui::CornerRadius::same(0),
                        color,
                    );
                }
            }
        }
        Mode::Scientific => {
            let body = egui::Rect::from_center_size(center, egui::vec2(13.0, 15.0));
            painter.rect_stroke(
                body,
                egui::CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            let cy = center.y + 2.5;
            let cx = center.x;
            painter.line_segment(
                [
                    egui::pos2(cx - 4.0, cy - 4.0),
                    egui::pos2(cx + 4.0, cy + 4.0),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    egui::pos2(cx + 4.0, cy - 4.0),
                    egui::pos2(cx - 4.0, cy + 4.0),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    egui::pos2(cx - 3.5, center.y - 6.0),
                    egui::pos2(cx + 3.5, center.y - 6.0),
                ],
                stroke,
            );
        }
        Mode::Graphing => {
            let left = center.x - 7.0;
            let right = center.x + 7.0;
            let top = center.y - 6.5;
            let bottom = center.y + 6.5;
            painter.line_segment(
                [egui::pos2(left, bottom), egui::pos2(right, bottom)],
                stroke,
            );
            painter.line_segment([egui::pos2(left, top), egui::pos2(left, bottom)], stroke);
            painter.add(egui::Shape::line(
                vec![
                    egui::pos2(left + 2.0, bottom - 2.0),
                    egui::pos2(center.x - 1.0, top + 4.0),
                    egui::pos2(center.x + 2.0, bottom - 5.0),
                    egui::pos2(right - 1.0, top + 1.0),
                ],
                stroke,
            ));
        }
        Mode::Programmer => {
            let body = egui::Rect::from_center_size(center, egui::vec2(10.0, 10.0));
            painter.rect_stroke(
                body,
                egui::CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            for offset in [-3.0, 3.0] {
                painter.line_segment(
                    [
                        egui::pos2(center.x + offset, body.top() - 2.5),
                        egui::pos2(center.x + offset, body.top()),
                    ],
                    stroke,
                );
                painter.line_segment(
                    [
                        egui::pos2(center.x + offset, body.bottom()),
                        egui::pos2(center.x + offset, body.bottom() + 2.5),
                    ],
                    stroke,
                );
                painter.line_segment(
                    [
                        egui::pos2(body.left() - 2.5, center.y + offset * 0.6),
                        egui::pos2(body.left(), center.y + offset * 0.6),
                    ],
                    stroke,
                );
                painter.line_segment(
                    [
                        egui::pos2(body.right(), center.y + offset * 0.6),
                        egui::pos2(body.right() + 2.5, center.y + offset * 0.6),
                    ],
                    stroke,
                );
            }
        }
        Mode::Date => {
            let body = egui::Rect::from_center_size(center, egui::vec2(14.0, 13.0));
            painter.rect_stroke(
                body,
                egui::CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.line_segment(
                [
                    egui::pos2(body.left(), body.top() + 4.0),
                    egui::pos2(body.right(), body.top() + 4.0),
                ],
                stroke,
            );
            for col in 0..2 {
                let x = body.left() + 4.0 + col as f32 * 6.0;
                painter.line_segment(
                    [
                        egui::pos2(x, body.top() - 2.0),
                        egui::pos2(x, body.top() + 1.5),
                    ],
                    stroke,
                );
                painter.rect_filled(
                    egui::Rect::from_center_size(
                        egui::pos2(x, body.bottom() - 4.0),
                        egui::vec2(2.0, 2.0),
                    ),
                    egui::CornerRadius::same(0),
                    color,
                );
            }
        }
        Mode::Unit => paint_swap_arrows(painter, center, color),
    }
}

fn paint_swap_arrows(painter: &egui::Painter, center: egui::Pos2, color: egui::Color32) {
    let stroke = egui::Stroke::new(1.2, color);
    let cy = center.y;
    painter.line_segment(
        [
            egui::pos2(center.x - 7.0, cy - 3.0),
            egui::pos2(center.x + 7.0, cy - 3.0),
        ],
        stroke,
    );
    painter.line_segment(
        [
            egui::pos2(center.x + 3.5, cy - 6.0),
            egui::pos2(center.x + 7.0, cy - 3.0),
        ],
        stroke,
    );
    painter.line_segment(
        [
            egui::pos2(center.x + 3.5, cy),
            egui::pos2(center.x + 7.0, cy - 3.0),
        ],
        stroke,
    );
    painter.line_segment(
        [
            egui::pos2(center.x - 7.0, cy + 3.0),
            egui::pos2(center.x + 7.0, cy + 3.0),
        ],
        stroke,
    );
    painter.line_segment(
        [
            egui::pos2(center.x - 3.5, cy),
            egui::pos2(center.x - 7.0, cy + 3.0),
        ],
        stroke,
    );
    painter.line_segment(
        [
            egui::pos2(center.x - 3.5, cy + 6.0),
            egui::pos2(center.x - 7.0, cy + 3.0),
        ],
        stroke,
    );
}

pub(super) fn paint_category_icon(
    painter: &egui::Painter,
    center: egui::Pos2,
    category: UnitCategory,
    color: egui::Color32,
) {
    let stroke = egui::Stroke::new(1.2, color);
    let c = center;
    match category {
        UnitCategory::Volume => {
            painter.add(egui::Shape::line(
                vec![
                    egui::pos2(c.x - 5.0, c.y - 6.0),
                    egui::pos2(c.x - 4.0, c.y + 5.0),
                    egui::pos2(c.x + 4.0, c.y + 5.0),
                    egui::pos2(c.x + 5.0, c.y - 6.0),
                ],
                stroke,
            ));
            painter.line_segment(
                [egui::pos2(c.x - 4.5, c.y), egui::pos2(c.x + 4.5, c.y)],
                stroke,
            );
        }
        UnitCategory::Length => {
            let rect = egui::Rect::from_center_size(c, egui::vec2(15.0, 6.0));
            painter.rect_stroke(
                rect,
                egui::CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Inside,
            );
            for offset in [-4.0, 0.0, 4.0] {
                painter.line_segment(
                    [
                        egui::pos2(c.x + offset, rect.top()),
                        egui::pos2(c.x + offset, rect.top() + 3.0),
                    ],
                    stroke,
                );
            }
        }
        UnitCategory::Mass => {
            painter.circle_stroke(egui::pos2(c.x, c.y - 4.5), 2.2, stroke);
            painter.add(egui::Shape::closed_line(
                vec![
                    egui::pos2(c.x - 4.5, c.y - 2.0),
                    egui::pos2(c.x + 4.5, c.y - 2.0),
                    egui::pos2(c.x + 6.0, c.y + 5.0),
                    egui::pos2(c.x - 6.0, c.y + 5.0),
                ],
                stroke,
            ));
        }
        UnitCategory::Temperature => {
            painter.line_segment(
                [egui::pos2(c.x, c.y - 6.0), egui::pos2(c.x, c.y + 2.0)],
                stroke,
            );
            painter.circle_stroke(egui::pos2(c.x, c.y + 4.0), 2.5, stroke);
            painter.line_segment(
                [
                    egui::pos2(c.x + 3.0, c.y - 4.0),
                    egui::pos2(c.x + 5.0, c.y - 4.0),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    egui::pos2(c.x + 3.0, c.y - 1.0),
                    egui::pos2(c.x + 5.0, c.y - 1.0),
                ],
                stroke,
            );
        }
        UnitCategory::Energy => {
            painter.add(egui::Shape::line(
                vec![
                    egui::pos2(c.x + 1.0, c.y - 7.0),
                    egui::pos2(c.x - 4.0, c.y + 1.0),
                    egui::pos2(c.x, c.y + 1.0),
                    egui::pos2(c.x - 1.0, c.y + 7.0),
                    egui::pos2(c.x + 4.0, c.y - 1.0),
                    egui::pos2(c.x, c.y - 1.0),
                ],
                stroke,
            ));
        }
        UnitCategory::Area => {
            let rect = egui::Rect::from_center_size(c, egui::vec2(13.0, 13.0));
            painter.rect_stroke(
                rect,
                egui::CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.line_segment(
                [
                    egui::pos2(rect.left() + 3.0, rect.bottom() - 3.0),
                    egui::pos2(rect.right() - 3.0, rect.top() + 3.0),
                ],
                stroke,
            );
        }
        UnitCategory::Speed => {
            painter.add(egui::Shape::line(
                (0..=8)
                    .map(|i| {
                        let angle = std::f32::consts::PI * (1.0 + i as f32 / 8.0);
                        egui::pos2(c.x + 6.5 * angle.cos(), c.y + 4.0 + 6.5 * angle.sin())
                    })
                    .collect(),
                stroke,
            ));
            painter.line_segment(
                [egui::pos2(c.x, c.y + 4.0), egui::pos2(c.x + 4.0, c.y - 2.0)],
                stroke,
            );
        }
        UnitCategory::Time => {
            painter.circle_stroke(c, 6.5, stroke);
            painter.line_segment([c, egui::pos2(c.x, c.y - 4.0)], stroke);
            painter.line_segment([c, egui::pos2(c.x + 3.0, c.y + 1.5)], stroke);
        }
        UnitCategory::Power => {
            for offset in [-3.0, 3.0] {
                painter.line_segment(
                    [
                        egui::pos2(c.x + offset, c.y - 7.0),
                        egui::pos2(c.x + offset, c.y - 2.0),
                    ],
                    stroke,
                );
            }
            let body =
                egui::Rect::from_center_size(egui::pos2(c.x, c.y + 2.0), egui::vec2(11.0, 8.0));
            painter.rect_stroke(
                body,
                egui::CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        UnitCategory::Data => {
            painter.circle_stroke(egui::pos2(c.x, c.y - 5.0), 5.0, stroke);
            painter.line_segment(
                [
                    egui::pos2(c.x - 5.0, c.y - 5.0),
                    egui::pos2(c.x - 5.0, c.y + 5.0),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    egui::pos2(c.x + 5.0, c.y - 5.0),
                    egui::pos2(c.x + 5.0, c.y + 5.0),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    egui::pos2(c.x - 5.0, c.y + 5.0),
                    egui::pos2(c.x + 5.0, c.y + 5.0),
                ],
                stroke,
            );
            painter.line_segment(
                [egui::pos2(c.x - 5.0, c.y), egui::pos2(c.x + 5.0, c.y)],
                stroke,
            );
        }
        UnitCategory::Pressure => {
            painter.circle_stroke(c, 6.0, stroke);
            painter.line_segment([c, egui::pos2(c.x + 3.0, c.y - 3.0)], stroke);
            painter.circle_filled(c, 1.2, color);
        }
        UnitCategory::Angle => {
            let corner = egui::pos2(c.x - 5.0, c.y + 5.0);
            painter.line_segment([corner, egui::pos2(c.x + 5.0, c.y + 5.0)], stroke);
            painter.line_segment([corner, egui::pos2(c.x + 4.0, c.y - 5.0)], stroke);
            painter.add(egui::Shape::line(
                (0..=5)
                    .map(|i| {
                        let angle = -std::f32::consts::FRAC_PI_4 * i as f32 / 5.0;
                        egui::pos2(corner.x + 5.0 * angle.cos(), corner.y + 5.0 * angle.sin())
                    })
                    .collect(),
                stroke,
            ));
        }
    }
}
