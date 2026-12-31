use eframe::egui;

use crate::calc::Programmer;
use crate::calc::ProgrammerAction;
use crate::calc::programmer::layout;
use crate::ui::fonts;
use crate::ui::theme::Theme;
use crate::ui::view::widgets::paint_focus_ring;

use super::super::BUTTON_CORNER_RADIUS;

pub(super) fn bit_panel(
    ui: &mut egui::Ui,
    programmer: &mut Programmer,
    theme: &Theme,
    size: egui::Vec2,
) {
    let (area, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let width = programmer.width();
    let error = programmer.error().is_some();
    let bits = programmer.value_bits();
    let rows = layout::bit_rows(width);
    let mut toggled = None;
    for row in 0..rows {
        for col in 0..layout::BIT_COLUMNS {
            let Some(index) = layout::bit_index(width, row, col) else {
                continue;
            };
            let (x, y, w, h) = layout::bit_cell_rect((size.x, size.y), rows, row, col);
            let rect = egui::Rect::from_min_size(area.min + egui::vec2(x, y), egui::vec2(w, h));
            let enabled = !error && index < width.bits() as usize;
            let set = enabled && (bits >> index) & 1 == 1;
            let sense = [egui::Sense::hover(), egui::Sense::click()][usize::from(enabled)];
            let response = ui.interact(rect, ui.scope_id().with(("bit", index)), sense);
            let hover = enabled && (response.hovered() || response.is_pointer_button_down_on());
            let (fill, text) = if !enabled {
                (theme.background, theme.disabled_text)
            } else if set {
                (theme.accent, theme.accent_text)
            } else if hover {
                (theme.function_key_hover, theme.key_text)
            } else {
                (theme.function_key_background, theme.key_text)
            };
            let painter = ui.painter();
            painter.rect(
                rect,
                egui::CornerRadius::same(BUTTON_CORNER_RADIUS),
                fill,
                egui::Stroke::new(1.0, theme.border),
                egui::StrokeKind::Inside,
            );
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                if set { "1" } else { "0" },
                fonts::semibold(12.0),
                text,
            );
            paint_focus_ring(painter, &response, rect, theme);
            let value = u8::from(set);
            let label = format!("{index} bit, value {value}");
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::Role::Button, enabled, set, label.as_str())
            });
            if enabled && response.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if enabled && response.clicked() {
                toggled = Some(index as u8);
            }
        }
        for group in 0..4 {
            let (x, y, w, h) = layout::bit_label_rect((size.x, size.y), rows, row, group);
            let low_bit = layout::bit_nibble_position(row, group);
            let rect = egui::Rect::from_min_size(area.min + egui::vec2(x, y), egui::vec2(w, h));
            ui.painter().text(
                egui::pos2(rect.right() - 4.0, rect.center().y),
                egui::Align2::RIGHT_CENTER,
                low_bit.to_string(),
                fonts::semibold(9.0),
                theme.expression_text,
            );
        }
    }
    if let Some(index) = toggled {
        programmer.handle(ProgrammerAction::ToggleBit(index));
    }
}
