use eframe::egui;

use crate::calc::format::FormatOptions;
use crate::ui::theme::Theme;
use crate::ui::view::{
    BACKSPACE_LABEL, BUTTON_CORNER_RADIUS, ButtonKind, KEY_SPACING, UnitUi, button_colors,
    grid_button_size,
};

use super::accessibility::paint_focus_ring;
use super::label_button;

const KEYPAD_COLUMNS: usize = 3;
const KEYPAD_ROWS: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UnitKey {
    Blank,
    ClearEntry,
    Backspace,
    Digit(u8),
    Decimal,
    ToggleSign,
}

const KEYPAD: [[UnitKey; KEYPAD_COLUMNS]; KEYPAD_ROWS] = [
    [UnitKey::Blank, UnitKey::ClearEntry, UnitKey::Backspace],
    [UnitKey::Digit(7), UnitKey::Digit(8), UnitKey::Digit(9)],
    [UnitKey::Digit(4), UnitKey::Digit(5), UnitKey::Digit(6)],
    [UnitKey::Digit(1), UnitKey::Digit(2), UnitKey::Digit(3)],
    [UnitKey::ToggleSign, UnitKey::Digit(0), UnitKey::Decimal],
];

impl UnitKey {
    fn label(self) -> &'static str {
        match self {
            Self::Blank => "",
            Self::ClearEntry => "CE",
            Self::Backspace => BACKSPACE_LABEL,
            Self::Digit(0) => "0",
            Self::Digit(1) => "1",
            Self::Digit(2) => "2",
            Self::Digit(3) => "3",
            Self::Digit(4) => "4",
            Self::Digit(5) => "5",
            Self::Digit(6) => "6",
            Self::Digit(7) => "7",
            Self::Digit(8) => "8",
            Self::Digit(9) => "9",
            Self::Digit(_) => "",
            Self::Decimal => ".",
            Self::ToggleSign => "±",
        }
    }

    fn label_for(self, format: FormatOptions) -> &'static str {
        match self {
            Self::Decimal if format.decimal_separator == ',' => ",",
            _ => self.label(),
        }
    }

    fn kind(self) -> ButtonKind {
        match self {
            Self::Digit(_) | Self::Decimal => ButtonKind::Key,
            Self::Blank | Self::ClearEntry | Self::Backspace | Self::ToggleSign => {
                ButtonKind::Function
            }
        }
    }

    fn apply(self, state: &mut UnitUi) {
        match self {
            Self::Blank => {}
            Self::ClearEntry => state.clear_entry(),
            Self::Backspace => state.backspace(),
            Self::Digit(digit) => state.press_digit(digit),
            Self::Decimal => state.press_decimal(),
            Self::ToggleSign => state.toggle_sign(),
        }
    }
}

pub(in crate::ui::view) fn unit_keypad(
    ui: &mut egui::Ui,
    state: &mut UnitUi,
    theme: &Theme,
    format: FormatOptions,
) {
    let available = ui.available_size();
    let size = grid_button_size(available, KEYPAD_COLUMNS, KEYPAD_ROWS);
    ui.spacing_mut().item_spacing = egui::vec2(KEY_SPACING, KEY_SPACING);
    for row in KEYPAD {
        ui.horizontal(|ui| {
            for key in row {
                if key == UnitKey::Blank {
                    ui.allocate_exact_size(size, egui::Sense::hover());
                } else {
                    let enabled = key != UnitKey::ToggleSign || state.supports_negative();
                    if label_button(ui, key.label_for(format), key.kind(), theme, size, enabled) {
                        key.apply(state);
                    }
                }
            }
        });
    }
}

pub(in crate::ui::view) fn swap_button(
    ui: &mut egui::Ui,
    theme: &Theme,
    size: egui::Vec2,
    label: &str,
    accessible_label: &str,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let colors = button_colors(theme, ButtonKind::Function);
    let pressed = response.is_pointer_button_down_on();
    let fill = if pressed || response.hovered() {
        colors.hover
    } else {
        colors.background
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(BUTTON_CORNER_RADIUS),
        fill,
        egui::Stroke::new(1.0, theme.border),
        egui::StrokeKind::Inside,
    );
    let galley = painter.layout_no_wrap(
        label.to_owned(),
        egui::FontId::proportional(13.0),
        colors.text,
    );
    let icon_width = 14.0;
    let gap = 5.0;
    let total = icon_width + gap + galley.size().x;
    let left = rect.center().x - total / 2.0;
    let center_y = rect.center().y;
    let right = left + icon_width;
    let stroke = egui::Stroke::new(1.5, colors.text);
    let top = center_y - 3.0;
    let bottom = center_y + 3.0;
    painter.line_segment([egui::pos2(left, top), egui::pos2(right, top)], stroke);
    painter.line_segment(
        [egui::pos2(right - 4.0, top - 3.0), egui::pos2(right, top)],
        stroke,
    );
    painter.line_segment(
        [egui::pos2(right, top), egui::pos2(right - 4.0, top + 3.0)],
        stroke,
    );
    painter.line_segment(
        [egui::pos2(left, bottom), egui::pos2(right, bottom)],
        stroke,
    );
    painter.line_segment(
        [
            egui::pos2(left + 4.0, bottom - 3.0),
            egui::pos2(left, bottom),
        ],
        stroke,
    );
    painter.line_segment(
        [
            egui::pos2(left, bottom),
            egui::pos2(left + 4.0, bottom + 3.0),
        ],
        stroke,
    );
    let text_pos = egui::pos2(left + icon_width + gap, center_y - galley.size().y / 2.0);
    painter.galley(text_pos, galley, colors.text);
    paint_focus_ring(painter, &response, rect, theme);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), accessible_label)
    });
    let response = response.on_hover_text(accessible_label);
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

#[cfg(test)]
#[path = "unit_keypad_tests.rs"]
mod tests;
