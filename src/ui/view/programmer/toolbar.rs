use eframe::egui;

use crate::calc::Programmer;
use crate::calc::programmer::layout::{
    KEY_GAP, MEMORY_BUTTON_WIDTH, OPERATOR_ROW_HEIGHT, OpenMenu,
    OpenMenu::{Bitwise, Memory, Shift},
    TOGGLE_BUTTON_WIDTH, WIDTH_BAR_HEIGHT, WIDTH_BUTTON_WIDTH,
};
use crate::i18n::programmer_text;
use crate::ui::fonts;
use crate::ui::theme::Theme;
use crate::ui::view::widgets::paint_focus_ring;
use crate::ui::view::{BUTTON_CORNER_RADIUS, active_language};

const MENU_FONT_SIZE: f32 = 13.0;

pub(super) struct Toolbar {
    pub keypad: egui::Response,
    pub bits: egui::Response,
    pub width: egui::Response,
    pub memory: egui::Response,
    pub memory_rect: egui::Rect,
}

struct BtnSpec<'a> {
    label: &'a str,
    active: bool,
    spoken: &'a str,
    chevron: bool,
    enabled: bool,
}

fn btn(ui: &mut egui::Ui, rect: egui::Rect, spec: BtnSpec<'_>, theme: &Theme) -> egui::Response {
    let BtnSpec {
        label,
        active,
        spoken,
        chevron,
        enabled,
    } = spec;
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let response = ui.interact(rect, ui.scope_id().with(spoken), sense);
    let fill = active.then_some(theme.function_key_hover);
    let fill =
        fill.or_else(|| (enabled && response.hovered()).then_some(theme.function_key_background));
    let painter = ui.painter();
    if let Some(fill) = fill {
        painter.rect_filled(rect, egui::CornerRadius::same(BUTTON_CORNER_RADIUS), fill);
    }
    let color = if enabled {
        theme.key_text
    } else {
        theme.disabled_text
    };
    let galley = painter.layout_no_wrap(label.to_owned(), fonts::semibold(MENU_FONT_SIZE), color);
    let text_w = galley.size().x;
    let left = rect.center().x - (text_w + if chevron { 12.0 } else { 0.0 }) / 2.0;
    painter.galley(
        egui::pos2(left, rect.center().y - galley.size().y / 2.0),
        galley,
        color,
    );
    if chevron {
        let cx = left + text_w + 8.5;
        let cy = rect.center().y;
        let dy = if active { -1.5 } else { 1.5 };
        let stroke = egui::Stroke::new(1.4, color);
        for dx in [-3.0, 3.0] {
            painter.line_segment(
                [egui::pos2(cx + dx, cy - dy), egui::pos2(cx, cy + dy)],
                stroke,
            );
        }
    }
    paint_focus_ring(painter, &response, rect, theme);
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, active, spoken));
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

pub(super) fn toolbar_row(
    ui: &mut egui::Ui,
    programmer: &Programmer,
    menu: OpenMenu,
    show_bits: bool,
    theme: &Theme,
) -> Toolbar {
    let row_w = ui.available_width();
    let (row, _) =
        ui.allocate_exact_size(egui::vec2(row_w, WIDTH_BAR_HEIGHT), egui::Sense::hover());
    let h = row.height();
    let toggle_w = TOGGLE_BUTTON_WIDTH.min((row.width() * 0.22).max(40.0));
    let keypad_rect = egui::Rect::from_min_size(row.min, egui::vec2(toggle_w, h));
    let bits_rect = egui::Rect::from_min_size(
        egui::pos2(keypad_rect.right() + KEY_GAP, row.top()),
        egui::vec2(toggle_w, h),
    );
    let memory_w = MEMORY_BUTTON_WIDTH.min((row.width() * 0.2).max(36.0));
    let memory_rect = egui::Rect::from_min_size(
        egui::pos2(row.right() - memory_w, row.top()),
        egui::vec2(memory_w, h),
    );
    let span_left = bits_rect.right() + KEY_GAP;
    let span_right = memory_rect.left() - KEY_GAP;
    let width_w = WIDTH_BUTTON_WIDTH.min((span_right - span_left).max(0.0));
    let width_rect = egui::Rect::from_min_size(
        egui::pos2(
            span_left + ((span_right - span_left) - width_w) / 2.0,
            row.top(),
        ),
        egui::vec2(width_w, h),
    );
    let language = active_language(ui.ctx());
    let error = programmer.error().is_some();
    let keypad_name = programmer_text(language, "Keypad");
    let keypad = btn(
        ui,
        keypad_rect,
        BtnSpec {
            label: "Keypad",
            active: !show_bits,
            spoken: keypad_name,
            chevron: false,
            enabled: true,
        },
        theme,
    );
    let bits_name = programmer_text(language, "Bit flip panel");
    let bits = btn(
        ui,
        bits_rect,
        BtnSpec {
            label: "Bits",
            active: show_bits,
            spoken: bits_name,
            chevron: false,
            enabled: true,
        },
        theme,
    );
    let label = programmer.width().label();
    let width_prefix = programmer_text(language, "Width");
    let spoken = format!("{width_prefix}: {label}");
    let width = btn(
        ui,
        width_rect,
        BtnSpec {
            label,
            active: false,
            spoken: &spoken,
            chevron: false,
            enabled: !error,
        },
        theme,
    );
    let memory_name = programmer_text(language, "Memory");
    let memory = btn(
        ui,
        memory_rect,
        BtnSpec {
            label: "M",
            active: menu == Memory,
            spoken: memory_name,
            chevron: true,
            enabled: !error,
        },
        theme,
    );
    Toolbar {
        keypad,
        bits,
        width,
        memory,
        memory_rect,
    }
}

pub(super) fn operator_row(
    ui: &mut egui::Ui,
    menu: OpenMenu,
    enabled: bool,
    theme: &Theme,
) -> (egui::Response, egui::Rect, egui::Response, egui::Rect) {
    let (row, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), OPERATOR_ROW_HEIGHT),
        egui::Sense::hover(),
    );
    let width = ((row.width() - KEY_GAP) / 2.0).max(0.0);
    let left = egui::Rect::from_min_size(row.min, egui::vec2(width, row.height()));
    let right = egui::Rect::from_min_size(
        egui::pos2(row.right() - width, row.top()),
        egui::vec2(width, row.height()),
    );
    let language = active_language(ui.ctx());
    let label = programmer_text(language, "Bitwise");
    let bitwise = btn(
        ui,
        left,
        BtnSpec {
            label,
            active: menu == Bitwise,
            spoken: label,
            chevron: true,
            enabled,
        },
        theme,
    );
    let label = programmer_text(language, "Bit Shift");
    let shift = btn(
        ui,
        right,
        BtnSpec {
            label,
            active: menu == Shift,
            spoken: label,
            chevron: true,
            enabled,
        },
        theme,
    );
    (bitwise, left, shift, right)
}
