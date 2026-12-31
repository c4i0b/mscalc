use eframe::egui;

use crate::calc::programmer::layout::{
    self, COLUMNS, KEY_GAP, KEY_ROWS, MENU_ITEM_HEIGHT, MenuValue, OpenMenu,
    OpenMenu::{Bitwise, Memory, Shift},
    PANEL_GAP, RADIX_GAP_AFTER, RADIX_LABEL_WIDTH, RADIX_ROW_HEIGHT, RADIX_SPACING,
};
use crate::calc::{Base, Programmer, ProgrammerAction};
use crate::i18n::programmer_text;
use crate::ui::fonts;

use super::super::theme::Theme;
use super::widgets::{label_button, paint_focus_ring};

mod bit_panel;
mod memory_menu;
mod toolbar;
use super::{BUTTON_CORNER_RADIUS, ButtonKind, active_language, button_colors};

const MENU_FONT_SIZE: f32 = 13.0;
const MENU_ID: &str = "programmer-open-menu";
const BITS_ID: &str = "programmer-bit-panel";

fn button_kind(kind: layout::KeyKind) -> ButtonKind {
    match kind {
        layout::KeyKind::Key => ButtonKind::Key,
        layout::KeyKind::Function => ButtonKind::Function,
        layout::KeyKind::Operator => ButtonKind::Operator,
        layout::KeyKind::Accent => ButtonKind::Accent,
    }
}

pub(super) fn show(ui: &mut egui::Ui, programmer: &mut Programmer, theme: &Theme) {
    let menu_id = egui::Id::unique(MENU_ID);
    let bits_id = egui::Id::unique(BITS_ID);
    let mut menu: OpenMenu = ui.data(|data| data.get_temp(menu_id).unwrap_or_default());
    let mut show_bits: bool = ui.data(|data| data.get_temp(bits_id).unwrap_or(false));
    let error = programmer.error().is_some();
    if error {
        menu = OpenMenu::None;
    }
    ui.spacing_mut().item_spacing = egui::vec2(KEY_GAP, 0.0);
    let available = ui.available_size();
    let radix_rows = programmer.display_rows();
    let (keypad_w, keypad_h) = layout::keypad_available(available.x, available.y, radix_rows.len());
    let (button_w, button_h) = layout::keypad_button_size(keypad_w, keypad_h);
    let button_size = egui::vec2(button_w, button_h);
    let radix_size = egui::vec2(available.x, RADIX_ROW_HEIGHT);
    for (index, (base, value)) in radix_rows.iter().enumerate() {
        if index > 0 {
            ui.add_space(RADIX_SPACING);
        }
        let selected = programmer.base() == *base;
        if radix_row(ui, *base, value, selected, !error, theme, radix_size) && !selected {
            programmer.handle(ProgrammerAction::SetBase(*base));
        }
    }
    ui.add_space(RADIX_GAP_AFTER);
    let toolbar = toolbar::toolbar_row(ui, programmer, menu, show_bits, theme);
    if toolbar.keypad.clicked() {
        show_bits = false;
        menu = OpenMenu::None;
    }
    if toolbar.bits.clicked() {
        show_bits = true;
        menu = OpenMenu::None;
    }
    if toolbar.memory.clicked() {
        menu = menu.toggle_if(true, Memory);
    }
    if toolbar.width.clicked() && programmer.error().is_none() {
        programmer.handle(ProgrammerAction::SetWidth(programmer.width().next()));
    }
    ui.add_space(PANEL_GAP);
    let mut bitwise_rect = None;
    let mut shift_rect = None;
    if !show_bits {
        let (bitwise, brect, shift, srect) = toolbar::operator_row(ui, menu, !error, theme);
        bitwise_rect = Some(brect);
        shift_rect = Some(srect);
        menu = menu.toggle_if(bitwise.clicked(), Bitwise);
        menu = menu.toggle_if(shift.clicked(), Shift);
        ui.add_space(PANEL_GAP);
    }
    if show_bits {
        if menu == Bitwise || menu == Shift {
            menu = OpenMenu::None;
        }
        let height = layout::bit_panel_height(available.y, radix_rows.len());
        bit_panel::bit_panel(ui, programmer, theme, egui::vec2(available.x, height));
    } else {
        let mode = programmer.shift_mode();
        for index in 0..KEY_ROWS {
            if index > 0 {
                ui.add_space(KEY_GAP);
            }
            let row = layout::keypad_row(index, mode);
            draw_row(ui, &row, theme, button_size, programmer);
        }
    }
    let anchor = match menu {
        Bitwise => bitwise_rect,
        Shift => shift_rect,
        Memory => Some(toolbar.memory_rect),
        OpenMenu::None => None,
    };
    let mut selected = None;
    let mut close = false;
    if let Some(anchor) = anchor {
        if menu == Memory {
            close = memory_menu::memory_menu(ui, anchor, programmer, theme).close_requested;
        } else {
            let current = layout::menu_selected(menu, programmer.shift_mode());
            let result = options_menu(ui.ctx(), anchor, menu, current, theme);
            selected = result.selected;
            close = result.close_requested;
        }
    }
    if let Some(value) = selected {
        programmer.handle(value.action());
    }
    if close || selected.is_some() {
        menu = OpenMenu::None;
    }
    ui.data_mut(|data| {
        data.insert_temp(menu_id, menu);
        data.insert_temp(bits_id, show_bits);
    });
}

struct MenuResult {
    selected: Option<MenuValue>,
    close_requested: bool,
}

fn options_menu(
    ctx: &egui::Context,
    trigger_rect: egui::Rect,
    menu: OpenMenu,
    selected: Option<MenuValue>,
    theme: &Theme,
) -> MenuResult {
    let mut result = MenuResult {
        selected: None,
        close_requested: false,
    };
    let options = layout::menu_options(menu);
    let language = active_language(ctx);
    let area = egui::Area::new(egui::Id::unique(layout::menu_id(menu)))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(trigger_rect.left(), trigger_rect.bottom() + 2.0))
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(theme.background)
                .stroke(egui::Stroke::new(1.0, theme.border))
                .corner_radius(egui::CornerRadius::same(BUTTON_CORNER_RADIUS))
                .inner_margin(egui::Margin::same(4))
                .show(ui, |ui| {
                    if menu == OpenMenu::Bitwise {
                        let gap = 2.0;
                        let width = (trigger_rect.width() - 8.0).max(150.0);
                        let cell_w = ((width - gap * 2.0) / 3.0).max(44.0);
                        ui.set_width(cell_w * 3.0 + gap * 2.0);
                        ui.spacing_mut().item_spacing = egui::vec2(gap, gap);
                        for row in 0..2 {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = gap;
                                for col in 0..3 {
                                    let (label, value) = options[row * 3 + col];
                                    let localized = programmer_text(language, label);
                                    let accessible = programmer_text(
                                        language,
                                        layout::option_accessible_label(label),
                                    );
                                    if menu_item(
                                        ui,
                                        cell_w,
                                        localized,
                                        accessible,
                                        selected == Some(value),
                                        egui::Role::MenuItem,
                                        theme,
                                    ) {
                                        result.selected = Some(value);
                                    }
                                }
                            });
                        }
                    } else {
                        ui.set_width((trigger_rect.width() - 8.0).max(88.0));
                        ui.spacing_mut().item_spacing = egui::vec2(0.0, 2.0);
                        for &(label, value) in options {
                            let localized = programmer_text(language, label);
                            let accessible =
                                programmer_text(language, layout::option_accessible_label(label));
                            let width = ui.available_width();
                            let role = match value {
                                MenuValue::Shift(layout::ShiftMenuItem::Mode(_)) => {
                                    egui::Role::RadioButton
                                }
                                _ => egui::Role::MenuItem,
                            };
                            if menu_item(
                                ui,
                                width,
                                localized,
                                accessible,
                                selected == Some(value),
                                role,
                                theme,
                            ) {
                                result.selected = Some(value);
                            }
                        }
                    }
                });
        });
    let pointer = ctx.input(|input| input.pointer.interact_pos());
    let outside = ctx.input(|input| input.pointer.any_click())
        && pointer
            .is_some_and(|pos| !area.response.rect.contains(pos) && !trigger_rect.contains(pos));
    result.close_requested = outside || ctx.input(|input| input.key_pressed(egui::Key::Escape));
    result
}

fn menu_item(
    ui: &mut egui::Ui,
    width: f32,
    label: &str,
    accessible: &str,
    selected: bool,
    role: egui::Role,
    theme: &Theme,
) -> bool {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(width, MENU_ITEM_HEIGHT), egui::Sense::click());
    let painter = ui.painter().clone();
    let fill = selected.then_some(theme.function_key_hover);
    let fill = fill.or_else(|| response.hovered().then_some(theme.function_key_background));
    if let Some(fill) = fill {
        painter.rect_filled(rect, egui::CornerRadius::same(BUTTON_CORNER_RADIUS), fill);
    }
    if selected {
        painter.rect_filled(
            egui::Rect::from_min_size(rect.min, egui::vec2(3.0, rect.height())),
            egui::CornerRadius::same(1),
            theme.accent,
        );
    }
    painter.text(
        egui::pos2(rect.left() + 12.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        fonts::semibold(MENU_FONT_SIZE),
        theme.key_text,
    );
    paint_focus_ring(&painter, &response, rect, theme);
    response.widget_info(|| match role {
        egui::Role::RadioButton => {
            egui::WidgetInfo::selected(role, ui.is_enabled(), selected, accessible)
        }
        _ => egui::WidgetInfo::labeled(role, ui.is_enabled(), accessible),
    });
    let _ = ui
        .ctx()
        .accesskit_node_builder(response.id, |node| node.set_selected(selected));
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

fn radix_row(
    ui: &mut egui::Ui,
    base: Base,
    value: &str,
    selected: bool,
    enabled: bool,
    theme: &Theme,
    size: egui::Vec2,
) -> bool {
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let kind = [ButtonKind::Function, ButtonKind::Accent][usize::from(selected)];
    let colors = button_colors(theme, kind);
    let hovered = enabled && (response.is_pointer_button_down_on() || response.hovered());
    let fill = [colors.background, colors.hover][usize::from(hovered)];
    let text = if enabled {
        colors.text
    } else {
        theme.disabled_text
    };
    let border = if selected { theme.accent } else { theme.border };
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(BUTTON_CORNER_RADIUS),
        fill,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    painter.text(
        egui::pos2(rect.left() + 8.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        base.label(),
        fonts::semibold(11.0),
        text,
    );
    let value_left = rect.left() + RADIX_LABEL_WIDTH;
    let max_width = (rect.right() - 8.0 - value_left).max(0.0);
    if !value.is_empty() {
        let mut galley =
            painter.layout_no_wrap(value.to_owned(), egui::FontId::proportional(12.0), text);
        if galley.size().x > max_width && galley.size().x > 0.0 {
            let scaled = (12.0 * max_width / galley.size().x).max(7.0);
            galley =
                painter.layout_no_wrap(value.to_owned(), egui::FontId::proportional(scaled), text);
        }
        painter.galley(
            egui::pos2(value_left, rect.center().y - galley.size().y / 2.0),
            galley,
            text,
        );
    }
    paint_focus_ring(painter, &response, rect, theme);
    let language = active_language(ui.ctx());
    let base_name = programmer_text(language, base.accessible_label());
    let accessible = if value.is_empty() {
        base_name.to_string()
    } else {
        format!("{base_name} {value}")
    };
    let spoken = accessible.as_str();
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, selected, spoken));
    let _ = ui
        .ctx()
        .accesskit_node_builder(response.id, |node| node.set_selected(selected));
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    enabled && response.clicked()
}

fn draw_row(
    ui: &mut egui::Ui,
    row: &[layout::KeyCell; COLUMNS],
    theme: &Theme,
    size: egui::Vec2,
    programmer: &mut Programmer,
) {
    ui.horizontal(|ui| {
        for spec in row {
            let kind = button_kind(spec.kind);
            match spec.action {
                Some(action) => {
                    let enabled = layout::action_enabled(
                        action,
                        programmer.base(),
                        programmer.error().is_some(),
                    );
                    let (label, effective) = if action == ProgrammerAction::ClearEntry {
                        (programmer.clear_label(), programmer.clear_action())
                    } else {
                        (spec.label, action)
                    };
                    if label_button(ui, label, kind, theme, size, enabled) {
                        programmer.handle(effective);
                    }
                }
                None => {
                    let _ = label_button(ui, spec.label, kind, theme, size, false);
                }
            }
        }
    });
}

#[cfg(test)]
#[path = "programmer/parity_tests.rs"]
mod parity_tests;
#[cfg(test)]
mod tests;
