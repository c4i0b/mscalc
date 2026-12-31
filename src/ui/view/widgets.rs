use eframe::egui;

use crate::calc::Action;
use crate::ui::fonts;
use crate::ui::theme::Theme;
use crate::ui::view::{BUTTON_CORNER_RADIUS, ButtonSpec, KEY_SPACING, grid_button_size};

mod accessibility;
mod buttons;
mod date_picker;
mod display;
mod focus;
mod icons;
mod memory;
mod memory_popup;
mod menu;
mod menu_icons;
mod scroll;
mod unit_keypad;

pub(super) use accessibility::paint_focus_ring;
pub(in crate::ui::view) use date_picker::{
    calendar_label, calendar_picker_panel, picker_toggle_button, show_result_card,
};
pub(super) use display::display;
pub(super) use focus::focused_control_takes_enter;
pub(super) use icons::{paint_history_icon, paint_menu_icon};
pub(super) use memory::{history_panel, memory_row};
pub(in crate::ui::view) use menu::{
    MenuContext, TopBarResponse, TopBarState, mode_menu, navigation_title, title_font,
};
pub(in crate::ui::view) use scroll::scroll_session_id;
pub(in crate::ui::view) use unit_keypad::{swap_button, unit_keypad};

use buttons::key_button;
pub(super) use buttons::label_button;

pub(super) fn keypad<const ROWS: usize, const COLUMNS: usize>(
    ui: &mut egui::Ui,
    grid: &[[ButtonSpec; COLUMNS]; ROWS],
    columns: usize,
    rows: usize,
    theme: &Theme,
    on_action: &mut dyn FnMut(Action),
) {
    let available = ui.available_size();
    let button_size = grid_button_size(available, columns, rows);
    ui.spacing_mut().item_spacing = egui::vec2(KEY_SPACING, KEY_SPACING);

    ui.vertical(|ui| {
        for row in grid {
            ui.horizontal(|ui| {
                for spec in row {
                    if key_button(ui, *spec, theme, button_size, true) {
                        on_action(spec.action);
                    }
                }
            });
        }
    });
}

pub(super) const SELECTOR_FONT_SIZE: f32 = 13.0;

pub(super) fn selector_font() -> egui::FontId {
    fonts::semibold(SELECTOR_FONT_SIZE)
}

pub(super) fn apply_controls(ui: &mut egui::Ui, theme: &Theme) {
    let visuals = ui.visuals_mut();
    visuals.override_text_color = Some(theme.key_text);
    visuals.extreme_bg_color = theme.key_background;
    visuals.panel_fill = theme.background;
    visuals.window_fill = theme.background;
    visuals.window_stroke = egui::Stroke::new(1.0, theme.border);
    visuals.selection.bg_fill = theme.accent;
    visuals.selection.stroke = egui::Stroke::new(1.0, theme.accent_text);
    let states = [
        (
            &mut visuals.widgets.inactive,
            theme.key_background,
            theme.function_key_background,
        ),
        (
            &mut visuals.widgets.hovered,
            theme.key_hover,
            theme.function_key_hover,
        ),
        (
            &mut visuals.widgets.active,
            theme.key_hover,
            theme.function_key_hover,
        ),
        (
            &mut visuals.widgets.open,
            theme.key_hover,
            theme.function_key_hover,
        ),
    ];
    for (widget, fill, weak) in states {
        widget.bg_fill = fill;
        widget.weak_bg_fill = weak;
        widget.bg_stroke = egui::Stroke::new(1.0, theme.border);
        widget.fg_stroke = egui::Stroke::new(1.0, theme.key_text);
        widget.corner_radius = egui::CornerRadius::same(BUTTON_CORNER_RADIUS);
    }
}

pub(super) fn caption(ui: &mut egui::Ui, text: &str, size: egui::Vec2, theme: &Theme) {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
    ui.painter().text(
        egui::pos2(rect.left(), rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        fonts::semibold(12.0),
        theme.expression_text,
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), text));
}

pub(super) fn selector_button(
    ui: &mut egui::Ui,
    label: &str,
    selected: bool,
    theme: &Theme,
    size: egui::Vec2,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let (fill, hover, text) = if selected {
        (theme.accent, theme.accent_hover, theme.accent_text)
    } else {
        (
            theme.function_key_background,
            theme.function_key_hover,
            theme.function_key_text,
        )
    };
    let pressed = response.is_pointer_button_down_on();
    let background = if pressed || response.hovered() {
        hover
    } else {
        fill
    };
    let border = if selected { theme.accent } else { theme.border };
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(BUTTON_CORNER_RADIUS),
        background,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        selector_font(),
        text,
    );
    paint_focus_ring(painter, &response, rect, theme);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, label)
    });
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

pub(super) fn text_input(
    ui: &mut egui::Ui,
    value: &mut String,
    width: f32,
    height: f32,
    hint: &str,
    font_size: f32,
) -> egui::Response {
    let font = egui::FontId::proportional(font_size);
    let row_height = ui.ctx().fonts_mut(|fonts| fonts.row_height(&font));
    let vertical_margin = ((height - row_height) / 2.0).round().max(0.0) as i8;
    ui.add_sized(
        [width, height],
        egui::TextEdit::singleline(value)
            .hint_text(hint)
            .font(font)
            .margin(egui::Margin::symmetric(8, vertical_margin)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key_event(key: egui::Key) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    #[test]
    fn selector_label_uses_semibold_family() {
        assert_eq!(selector_font(), fonts::semibold(SELECTOR_FONT_SIZE));
    }

    #[test]
    fn selector_button_exposes_selected_state_and_activates_from_keyboard() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let theme = Theme::light();
        let mut activated = false;
        let mut frame = |events, capture_tree: bool| -> Option<egui::accesskit::TreeUpdate> {
            let input = egui::RawInput {
                events,
                ..egui::RawInput::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                if selector_button(ui, "HEX", true, &theme, egui::vec2(80.0, 26.0)) {
                    activated = true;
                }
            });
            let tree = if capture_tree {
                output.platform_output.accesskit_update.take()
            } else {
                None
            };
            output.textures_delta.clear();
            tree
        };
        let update = frame(Vec::new(), true).expect("accesskit tree update");
        assert!(update.nodes.iter().any(|(_, node)| {
            node.role() == egui::Role::Button
                && node.label() == Some("HEX")
                && node.toggled() == Some(egui::accesskit::Toggled::True)
        }));
        frame(vec![key_event(egui::Key::Tab)], false);
        frame(vec![key_event(egui::Key::Space)], false);
        assert!(activated, "Space should activate the focused selector");
    }

    #[test]
    fn shared_widgets_expose_roles_labels_and_selected_state() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let theme = Theme::light();
        let mut value = "42".to_owned();
        let mut frame = |capture: bool| -> Option<egui::accesskit::TreeUpdate> {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                caption(ui, "Caption", egui::vec2(80.0, 16.0), &theme);
                selector_button(ui, "HEX", true, &theme, egui::vec2(80.0, 26.0));
                text_input(ui, &mut value, 80.0, 28.0, "Value", 14.0);
            });
            let tree = if capture {
                output.platform_output.accesskit_update.take()
            } else {
                None
            };
            output.textures_delta.clear();
            tree
        };
        frame(false);
        let update = frame(true).expect("accesskit tree update");
        assert!(update.nodes.iter().any(|(_, node)| {
            node.role() == egui::Role::Label && node.value() == Some("Caption")
        }));
        assert!(update.nodes.iter().any(|(_, node)| {
            node.role() == egui::Role::Button
                && node.label() == Some("HEX")
                && node.toggled() == Some(egui::accesskit::Toggled::True)
        }));
        assert!(
            update
                .nodes
                .iter()
                .any(|(_, node)| node.role() == egui::Role::TextInput)
        );
    }
    #[test]
    fn text_input_centers_value_vertically_within_requested_height() {
        for (height, font_size) in [(36.0, 16.0), (32.0, 15.0)] {
            let ctx = egui::Context::default();
            crate::ui::fonts::install(&ctx);
            let theme = Theme::light();
            let mut value = "01/01/2024".to_owned();
            let mut input_rect = egui::Rect::NOTHING;
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(360.0, 200.0));
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..egui::RawInput::default()
                },
                |ui| {
                    apply_controls(ui, &theme);
                    let response = text_input(ui, &mut value, 300.0, height, "Date", font_size);
                    input_rect = response.rect;
                },
            );
            output.textures_delta.clear();
            fn collect(shape: &egui::Shape, out: &mut Vec<egui::Rect>) {
                match shape {
                    egui::Shape::Text(text) => {
                        out.push(egui::Rect::from_min_size(text.pos, text.galley.size()));
                    }
                    egui::Shape::Vec(shapes) => {
                        for shape in shapes {
                            collect(shape, out);
                        }
                    }
                    _ => {}
                }
            }
            let mut text_rects = Vec::new();
            for clipped in &output.shapes {
                collect(&clipped.shape, &mut text_rects);
            }
            assert_eq!(
                text_rects.len(),
                1,
                "expected one text shape: {text_rects:?}"
            );
            assert!(
                (input_rect.height() - height).abs() <= 0.5,
                "field height {} does not match requested {height}",
                input_rect.height()
            );
            let text_center = text_rects[0].center().y;
            assert!(
                (text_center - input_rect.center().y).abs() <= 0.5,
                "text center {text_center} is not centered in field {:?}",
                input_rect
            );
        }
    }
}
