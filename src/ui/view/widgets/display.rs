use eframe::egui;

use crate::i18n::{Language, display_accessible_label as i18n_display_accessible_label};
use crate::ui::fonts;
use crate::ui::theme::Theme;
use crate::ui::view::standard::{DisplayMenuState, DisplayResponse};
use crate::ui::view::{
    DISPLAY_BOTTOM_PADDING, DISPLAY_FONT_SIZE, DISPLAY_HORIZONTAL_PADDING,
    DISPLAY_VERTICAL_PADDING, EXPRESSION_FONT_SIZE,
};

use super::accessibility::{display_accessible_label, paint_focus_ring};

const COMPACT_DISPLAY_FONT_SIZE: f32 = 56.0;
const MIN_DISPLAY_FONT_SIZE: f32 = 12.0;

pub(super) fn result_font() -> egui::FontId {
    fonts::semibold(DISPLAY_FONT_SIZE)
}

pub(super) fn compact_result_font() -> egui::FontId {
    fonts::semibold(COMPACT_DISPLAY_FONT_SIZE)
}

pub(super) fn expression_font() -> egui::FontId {
    egui::FontId::proportional(EXPRESSION_FONT_SIZE)
}

pub(in crate::ui::view) fn display(
    ui: &mut egui::Ui,
    text: &str,
    expression_text: &str,
    theme: &Theme,
    height: f32,
    compact: bool,
) -> DisplayResponse {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(width, height),
        egui::Sense::focusable_noninteractive(),
    );
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, egui::CornerRadius::ZERO, theme.display_background);

    let max_text_width = (rect.width() - 2.0 * DISPLAY_HORIZONTAL_PADDING).max(0.0);

    if !compact {
        let mut expression_job = egui::text::LayoutJob::simple(
            expression_text.to_string(),
            expression_font(),
            theme.expression_text,
            max_text_width,
        );
        expression_job.halign = egui::Align::RIGHT;
        expression_job.wrap.max_rows = 1;
        expression_job.wrap.break_anywhere = true;
        let expression = painter.layout_job(expression_job);
        painter.galley(
            egui::pos2(
                rect.right() - DISPLAY_HORIZONTAL_PADDING,
                rect.top() + DISPLAY_VERTICAL_PADDING,
            ),
            expression,
            theme.expression_text,
        );
    }

    let base_size = if compact {
        compact_result_font().size
    } else {
        result_font().size
    };
    let font = fitted_result_font(&painter, text, base_size, max_text_width);
    let display = painter.layout_no_wrap(text.to_string(), font, theme.display_text);
    let display_top = rect.bottom() - DISPLAY_BOTTOM_PADDING - display.size().y;
    let display_left = rect.right() - DISPLAY_HORIZONTAL_PADDING - display.size().x;
    painter.galley(
        egui::pos2(display_left, display_top),
        display,
        theme.display_text,
    );
    paint_focus_ring(&painter, &response, rect, theme);
    let language = super::super::active_language(ui.ctx());
    let label_expression = if compact { "" } else { expression_text };
    let accessible = match language {
        Language::En => display_accessible_label(text, label_expression),
        _ => i18n_display_accessible_label(language, text, label_expression),
    };
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), accessible.clone())
    });

    let menu_state = DisplayMenuState::new(clipboard_can_paste(ui.ctx()));
    let popup_id = egui::Popup::default_response_id(&response);
    let menu_was_open = egui::Popup::is_id_open(ui.ctx(), popup_id);
    let keyboard_open = response.has_focus() && display_menu_key_pressed(ui);
    let open_command = (response.container_secondary_clicked() || keyboard_open)
        .then_some(egui::SetOpenCommand::Bool(true));
    let mut action = None;
    let mut focus_first = keyboard_open;
    egui::Popup::menu(&response)
        .id(popup_id)
        .open_memory(open_command)
        .show(|ui| {
            for item in menu_state.items() {
                let label = item.action.label(language);
                let accessible = item.action.accessible_label(language);
                let button = ui.add_enabled(item.enabled, egui::Button::new(label));
                let enabled = item.enabled && ui.is_enabled();
                button.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::MenuItem, enabled, accessible)
                });
                if focus_first && item.enabled {
                    button.request_focus();
                    focus_first = false;
                }
                if button.clicked() {
                    action = Some(item.action);
                    ui.close();
                }
            }
        });
    let menu_open = egui::Popup::is_id_open(ui.ctx(), popup_id);
    if menu_was_open && !menu_open {
        response.request_focus();
    }
    if action == Some(crate::ui::view::standard::DisplayAction::CopyValue) {
        ui.ctx().data_mut(|data| {
            data.insert_temp(egui::Id::unique("display-clipboard-can-paste"), true)
        });
    }
    DisplayResponse { action, menu_open }
}

fn fitted_result_font(
    painter: &egui::Painter,
    text: &str,
    base_size: f32,
    max_width: f32,
) -> egui::FontId {
    let mut size = base_size;
    loop {
        let font = fonts::semibold(size);
        let galley = painter.layout_no_wrap(text.to_owned(), font.clone(), egui::Color32::WHITE);
        if galley.size().x <= max_width || size <= MIN_DISPLAY_FONT_SIZE {
            return font;
        }
        size = (size - 1.0).max(MIN_DISPLAY_FONT_SIZE);
    }
}

fn clipboard_can_paste(ctx: &egui::Context) -> bool {
    let id = egui::Id::unique("display-clipboard-can-paste");
    let pasted = ctx.input(|input| {
        input.events.iter().rev().find_map(|event| match event {
            egui::Event::Paste(text) => Some(!text.trim().is_empty()),
            _ => None,
        })
    });
    if let Some(can_paste) = pasted {
        ctx.data_mut(|data| data.insert_temp(id, can_paste));
        return can_paste;
    }
    ctx.data(|data| data.get_temp(id).unwrap_or(true))
}

fn display_menu_key_pressed(ui: &egui::Ui) -> bool {
    ui.input(|input| {
        input.events.iter().any(|event| match event {
            egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } => is_display_menu_key(*key, *modifiers),
            _ => false,
        })
    })
}

fn is_display_menu_key(key: egui::Key, modifiers: egui::Modifiers) -> bool {
    match key {
        egui::Key::Menu => modifiers.is_none(),
        egui::Key::F10 => {
            modifiers.shift
                && !modifiers.ctrl
                && !modifiers.alt
                && !modifiers.command
                && !modifiers.mac_cmd
        }
        _ => false,
    }
}

#[cfg(test)]
#[path = "display_tests.rs"]
mod tests;
