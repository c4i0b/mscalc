use std::f32::consts::TAU;

use eframe::egui;

const HISTORY_ICON_RADIUS: f32 = 8.0;
const HISTORY_ICON_GAP: f32 = 0.94;
const HISTORY_ICON_TIP_ANGLE: f32 = -2.52;
const HISTORY_ARC_SEGMENTS: usize = 32;
const HISTORY_ARROW_BACK: f32 = 3.6;
const HISTORY_ARROW_HALF_WIDTH: f32 = 2.1;
const HISTORY_HAND_UP: f32 = 4.4;
const HISTORY_HAND_RIGHT: f32 = 3.4;

struct HistoryIconGeometry {
    arc: Vec<egui::Pos2>,
    arrow: [egui::Pos2; 3],
    hand_up: egui::Pos2,
    hand_right: egui::Pos2,
}

fn polar(center: egui::Pos2, radius: f32, angle: f32) -> egui::Pos2 {
    egui::pos2(
        center.x + radius * angle.cos(),
        center.y + radius * angle.sin(),
    )
}

fn history_icon_geometry(center: egui::Pos2) -> HistoryIconGeometry {
    let span = TAU - HISTORY_ICON_GAP;
    let start = HISTORY_ICON_TIP_ANGLE + span;
    let mut arc = Vec::with_capacity(HISTORY_ARC_SEGMENTS + 1);
    for step in 0..=HISTORY_ARC_SEGMENTS {
        let t = step as f32 / HISTORY_ARC_SEGMENTS as f32;
        arc.push(polar(center, HISTORY_ICON_RADIUS, start - span * t));
    }
    let tip = polar(center, HISTORY_ICON_RADIUS, HISTORY_ICON_TIP_ANGLE);
    let tangent = egui::vec2(HISTORY_ICON_TIP_ANGLE.sin(), -HISTORY_ICON_TIP_ANGLE.cos());
    let radial = egui::vec2(HISTORY_ICON_TIP_ANGLE.cos(), HISTORY_ICON_TIP_ANGLE.sin());
    let base = tip - tangent * HISTORY_ARROW_BACK;
    HistoryIconGeometry {
        arc,
        arrow: [
            tip,
            base + radial * HISTORY_ARROW_HALF_WIDTH,
            base - radial * HISTORY_ARROW_HALF_WIDTH,
        ],
        hand_up: egui::pos2(center.x, center.y - HISTORY_HAND_UP),
        hand_right: egui::pos2(center.x + HISTORY_HAND_RIGHT, center.y),
    }
}

pub(in crate::ui::view) fn paint_menu_icon(
    painter: &egui::Painter,
    center: egui::Pos2,
    color: egui::Color32,
) {
    let half_width = 8.0;
    let stroke = egui::Stroke::new(1.5, color);
    for offset in [-4.0, 0.0, 4.0] {
        painter.line_segment(
            [
                egui::pos2(center.x - half_width, center.y + offset),
                egui::pos2(center.x + half_width, center.y + offset),
            ],
            stroke,
        );
    }
}

pub(in crate::ui::view) fn paint_history_icon(
    painter: &egui::Painter,
    center: egui::Pos2,
    color: egui::Color32,
) {
    let geometry = history_icon_geometry(center);
    let stroke = egui::Stroke::new(1.5, color);
    painter.add(egui::Shape::line(geometry.arc, stroke));
    painter.add(egui::Shape::convex_polygon(
        geometry.arrow.to_vec(),
        color,
        egui::Stroke::NONE,
    ));
    painter.add(egui::Shape::line(
        vec![geometry.hand_up, center, geometry.hand_right],
        stroke,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_icon_geometry_stays_inside_hit_area_with_clean_gap_and_arrow() {
        let center = egui::pos2(335.0, 24.0);
        let geometry = history_icon_geometry(center);
        let hit = egui::Rect::from_center_size(center, egui::vec2(32.0, 32.0));
        for point in geometry
            .arc
            .iter()
            .chain(geometry.arrow.iter())
            .chain([geometry.hand_up, geometry.hand_right].iter())
        {
            assert!(hit.contains(*point), "{point:?} outside {hit:?}");
        }
        let tip = geometry.arrow[0];
        let last = *geometry.arc.last().unwrap();
        assert!((tip - last).length() < 0.001);
        let start = geometry.arc[0] - center;
        let tip_vector = tip - center;
        let start_angle = start.y.atan2(start.x);
        let tip_angle = tip_vector.y.atan2(tip_vector.x);
        let gap = (tip_angle - start_angle).abs() % TAU;
        let gap = gap.min(TAU - gap);
        assert!(gap < 1.2, "history icon gap too wide: {gap}");
        let tip_distance = (tip - center).length();
        assert!((tip_distance - HISTORY_ICON_RADIUS).abs() < 0.001);
        let wing_a = (geometry.arrow[1] - tip).length();
        let wing_b = (geometry.arrow[2] - tip).length();
        assert!((wing_a - wing_b).abs() < 0.001, "arrowhead not centered");
        for length in [
            (geometry.hand_up - center).length(),
            (geometry.hand_right - center).length(),
        ] {
            assert!(length + 1.5 < HISTORY_ICON_RADIUS, "hands too close to arc");
        }
    }
}
