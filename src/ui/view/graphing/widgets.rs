use eframe::egui;

use crate::calc::graphing::{GraphKeyAction, GraphTab, OperatorMenu};
use crate::i18n::{graphing_error_message_label, graphing_text};
use crate::ui::theme::Theme;
use crate::ui::view::widgets::selector_button;
use crate::ui::view::{KEY_SPACING, active_language};

use super::render::{icon_button, menu_item, menu_trigger_button};
use super::{Ctx, GraphingUi};

pub(super) fn area<R>(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    id: &str,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> Option<R> {
    if rect.width() <= 1.0 || rect.height() <= 1.0 {
        return None;
    }
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .id_salt(id)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    Some(add(&mut child))
}

pub(super) fn compact_tabs(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    state: &mut GraphingUi,
    theme: &Theme,
) {
    let language = active_language(ui.ctx());
    area(ui, rect, "graph-tabs", |ui| {
        ui.spacing_mut().item_spacing = egui::vec2(KEY_SPACING, 0.0);
        let size = egui::vec2((rect.width() - KEY_SPACING) / 2.0, rect.height());
        ui.horizontal(|ui| {
            for (tab, text) in [(GraphTab::Graph, "Graph"), (GraphTab::Keypad, "Keypad")] {
                let label = graphing_text(language, text);
                if selector_button(ui, label, state.tab == tab, theme, size) {
                    state.tab = tab;
                }
            }
        });
    });
}

pub(super) fn expression_input_id() -> egui::Id {
    egui::Id::unique("graph-expression-input")
}

pub(super) fn sync_editor_state(ctx: &egui::Context, state: &GraphingUi) {
    let mut edit_state = egui::TextEdit::load_state(ctx, expression_input_id()).unwrap_or_default();
    let anchor = state.editor.anchor().unwrap_or(state.editor.cursor());
    let focus = state.editor.cursor();
    let range = egui::text::CCursorRange {
        primary: egui::text::CCursor::new(focus),
        secondary: egui::text::CCursor::new(anchor),
        h_pos: None,
    };
    edit_state.cursor.set_char_range(Some(range));
    egui::TextEdit::store_state(ctx, expression_input_id(), edit_state);
}

pub(super) fn equation_input(ui: &mut egui::Ui, rect: egui::Rect, ctx: &mut Ctx) {
    let language = active_language(ui.ctx());
    let theme = ctx.theme;
    area(ui, rect, "graph-input", |ui| {
        ui.spacing_mut().item_spacing = egui::vec2(4.0, 0.0);
        ui.horizontal(|ui| {
            let (dot, _) =
                ui.allocate_exact_size(egui::vec2(8.0, rect.height()), egui::Sense::hover());
            let active = ctx.state.active_row();
            let color_index = ctx.graph.equation_color(active).unwrap_or(active);
            let color = super::render::curve_color(color_index, theme);
            ui.painter().circle_filled(dot.center(), 4.0, color);
            ui.label("y =");
            let h = rect.height().min(28.0);
            let control = egui::vec2(22.0, h);
            let plus_width = if ctx.graph.can_add_equation() {
                28.0
            } else {
                0.0
            };
            let width = (ui.available_width() - plus_width - 2.0 * (control.x + 4.0)).max(40.0);
            let edit = egui::TextEdit::singleline(&mut ctx.state.input)
                .id(expression_input_id())
                .desired_width(width)
                .hint_text("Enter an expression");
            let output = edit.show(ui);
            if let Some(range) = output
                .cursor_range
                .or_else(|| output.state.cursor.char_range())
            {
                let anchor = range.secondary.index.0;
                let focus = range.primary.index.0;
                ctx.state.sync_selection(anchor, focus);
            }
            if output.response.changed() {
                ctx.state.apply_input(ctx.graph);
            }
            let left = graphing_text(language, "Cursor left");
            if icon_button(ui, "←", left, theme, control) {
                ctx.state.move_cursor(-1);
            }
            let right = graphing_text(language, "Cursor right");
            if icon_button(ui, "→", right, theme, control) {
                ctx.state.move_cursor(1);
            }
            if ctx.graph.can_add_equation()
                && ui.add_sized([28.0, h], egui::Button::new("+")).clicked()
            {
                ctx.state.add_equation(ctx.graph);
            }
        });
        if let Some(error) = &ctx.state.error {
            ui.label(
                egui::RichText::new(graphing_error_message_label(
                    language,
                    "Invalid expression",
                    error,
                ))
                .size(10.0)
                .color(ui.visuals().error_fg_color),
            );
        }
    });
}

pub(super) fn operator_bar(ui: &mut egui::Ui, rect: egui::Rect, ctx: &mut Ctx) {
    let language = active_language(ui.ctx());
    let theme = ctx.theme;
    let anchors = area(ui, rect, "graph-operators", |ui| {
        ui.spacing_mut().item_spacing = egui::vec2(KEY_SPACING, 0.0);
        let width = ((rect.width() - KEY_SPACING * 2.0) / 3.0).max(0.0);
        let size = egui::vec2(width, rect.height().min(24.0));
        let mut anchors = [egui::Rect::NOTHING; 3];
        let mut opened = ctx.state.flyout;
        ui.horizontal(|ui| {
            for (index, menu) in OperatorMenu::ALL.into_iter().enumerate() {
                let label = graphing_text(language, menu.short_label());
                let accessible = graphing_text(language, menu.label());
                let open = opened == Some(menu);
                let (clicked, button_rect) =
                    menu_trigger_button(ui, label, accessible, open, theme, size);
                anchors[index] = button_rect;
                if clicked {
                    opened = if open { None } else { Some(menu) };
                }
            }
        });
        ctx.state.flyout = opened;
        anchors
    });
    let (Some(menu), Some(anchors)) = (ctx.state.flyout, anchors) else {
        return;
    };
    let anchor = match menu {
        OperatorMenu::Trig => anchors[0],
        OperatorMenu::Func => anchors[1],
        OperatorMenu::Inequality => anchors[2],
    };
    let (chosen, dismissed) = flyout_menu(ui, anchor, menu, theme, &anchors);
    if let Some(token) = chosen {
        ctx.state
            .apply_key(ctx.graph, GraphKeyAction::Insert(token));
        ctx.state.flyout = None;
    } else if dismissed {
        ctx.state.flyout = None;
    }
}

fn flyout_menu(
    ui: &egui::Ui,
    anchor: egui::Rect,
    menu: OperatorMenu,
    theme: &Theme,
    opener_rects: &[egui::Rect; 3],
) -> (Option<&'static str>, bool) {
    let mut chosen = None;
    let width = anchor.width().max(184.0);
    let screen = ui.ctx().input(|input| input.content_rect());
    let x = anchor
        .left()
        .min(screen.right() - width - 4.0)
        .max(screen.left() + 4.0);
    let area = egui::Area::new(egui::Id::unique("graph-operator-flyout"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(x, anchor.bottom() + 2.0))
        .show(ui.ctx(), |ui| {
            egui::Frame::new()
                .fill(theme.background)
                .stroke(egui::Stroke::new(1.0, theme.border))
                .corner_radius(egui::CornerRadius::same(4))
                .inner_margin(egui::Margin::same(4))
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
                    let item_width = (width - 10.0) / 2.0;
                    for pair in menu.items().chunks(2) {
                        ui.horizontal(|ui| {
                            for item in pair {
                                if menu_item(ui, item.label, theme, item_width) {
                                    chosen = Some(item.token);
                                }
                            }
                        });
                    }
                });
        });
    let menu_rect = area.response.rect;
    let pointer = ui.input(|input| input.pointer.interact_pos());
    let clicked = ui.input(|input| input.pointer.any_click());
    let on_opener = pointer.is_some_and(|pos| opener_rects.iter().any(|rect| rect.contains(pos)));
    let outside = clicked && pointer.is_some_and(|pos| !menu_rect.contains(pos) && !on_opener);
    let dismissed = outside || ui.input(|input| input.key_pressed(egui::Key::Escape));
    (chosen, dismissed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operator_trigger_labels_leave_room_for_painted_chevron() {
        for menu in OperatorMenu::ALL {
            let short = menu.short_label();
            assert!(!short.contains('▾'));
            assert!(!short.contains('⟲'));
            assert!(!menu.label().contains('▾'));
        }
    }
}
