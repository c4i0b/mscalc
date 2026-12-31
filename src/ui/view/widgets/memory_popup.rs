use eframe::egui;

use crate::calc::Action;
use crate::i18n::{
    Language, memory_clear_all_label, memory_empty_label, memory_list_label,
    memory_slot_action_label, memory_slot_recall_label,
};
use crate::ui::fonts;
use crate::ui::theme::Theme;
use crate::ui::view::{BUTTON_CORNER_RADIUS, active_language};

use super::accessibility::paint_focus_ring;
use super::memory::{MemoryHost, trash_button};

const POPUP_HEADER_HEIGHT: f32 = 28.0;
const POPUP_MAX_LIST_HEIGHT: f32 = 300.0;
const POPUP_SLOT_HEIGHT: f32 = 34.0;
const POPUP_ACTION_HEIGHT: f32 = 24.0;
const POPUP_ACTION_WIDTH: f32 = 38.0;
const POPUP_ACTION_FONT_SIZE: f32 = 12.0;
const POPUP_INSET: f32 = 8.0;

enum PopupAction {
    Recall(usize),
    ClearSlot(usize),
    AddSlot(usize),
    SubtractSlot(usize),
    ClearAll,
}

pub(super) fn memory_popup<T: MemoryHost>(
    ui: &mut egui::Ui,
    anchor: egui::Rect,
    host: &mut T,
    theme: &Theme,
) -> bool {
    let language = active_language(ui.ctx());
    let slots: Vec<String> = (0..host.memory_slots().len())
        .filter_map(|index| host.memory_slot_text(index))
        .collect();
    let screen = ui.ctx().content_rect();
    let width = (screen.width() - 16.0).max(120.0);
    let x = screen.left() + (screen.width() - width) / 2.0;
    let y = (anchor.bottom() + 2.0).min((screen.bottom() - 96.0).max(screen.top() + 4.0));
    let mut action = None;
    let mut close = false;
    let area = egui::Area::new(egui::Id::unique("memory-list-popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(x, y))
        .show(ui.ctx(), |ui| {
            egui::Frame::new()
                .fill(theme.background)
                .stroke(egui::Stroke::new(1.0, theme.border))
                .corner_radius(egui::CornerRadius::same(BUTTON_CORNER_RADIUS))
                .inner_margin(egui::Margin::same(6))
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing = egui::vec2(0.0, 2.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(memory_list_label(language))
                                .size(13.0)
                                .color(theme.display_text),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let clear = trash_button(
                                ui,
                                egui::vec2(28.0, 24.0),
                                !slots.is_empty(),
                                memory_clear_all_label(language),
                                theme,
                            );
                            if !slots.is_empty() && clear.clicked() {
                                action = Some(PopupAction::ClearAll);
                            }
                        });
                    });
                    if slots.is_empty() {
                        ui.set_height(POPUP_HEADER_HEIGHT);
                        ui.centered_and_justified(|ui| {
                            ui.colored_label(theme.expression_text, memory_empty_label(language));
                        });
                        return;
                    }
                    ui.separator();
                    let max_height =
                        (screen.bottom() - y - 64.0).clamp(80.0, POPUP_MAX_LIST_HEIGHT);
                    let scroll_id = super::scroll_session_id(ui.ctx(), "memory-popup-scroll");
                    egui::ScrollArea::vertical()
                        .id_salt(scroll_id)
                        .max_height(max_height)
                        .show(ui, |ui| {
                            for (index, text) in slots.iter().enumerate() {
                                if slot_value_row(ui, index, text, language, theme, &mut action) {
                                    slot_action_row(ui, index, language, theme, &mut action);
                                }
                            }
                        });
                });
        });
    if let Some(action) = action {
        match action {
            PopupAction::Recall(index) => {
                host.recall_memory_slot(index);
                close = true;
            }
            PopupAction::ClearSlot(index) => {
                host.clear_memory_slot(index);
                close = !host.has_memory();
            }
            PopupAction::AddSlot(index) => host.memory_add_slot(index),
            PopupAction::SubtractSlot(index) => host.memory_subtract_slot(index),
            PopupAction::ClearAll => {
                host.handle_memory_action(Action::MemoryClear);
                close = true;
            }
        }
    }
    let popup_rect = area.response.rect;
    let pointer = ui.input(|input| input.pointer.interact_pos());
    let clicked = ui.input(|input| input.pointer.any_click());
    let outside =
        clicked && pointer.is_some_and(|pos| !popup_rect.contains(pos) && !anchor.contains(pos));
    let escape = ui.input(|input| input.key_pressed(egui::Key::Escape));
    close || outside || escape
}

fn slot_value_row(
    ui: &mut egui::Ui,
    index: usize,
    text: &str,
    language: Language,
    theme: &Theme,
    action: &mut Option<PopupAction>,
) -> bool {
    let size = egui::vec2(ui.available_width(), POPUP_SLOT_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let active = response.hovered() || response.has_focus() || response.is_pointer_button_down_on();
    if active {
        let fill = if response.is_pointer_button_down_on() {
            theme.function_key_hover
        } else {
            theme.function_key_background
        };
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(BUTTON_CORNER_RADIUS), fill);
    }
    let painter = ui.painter().clone();
    let clipped = painter.with_clip_rect(rect.shrink2(egui::vec2(POPUP_INSET, 0.0)));
    clipped.text(
        egui::pos2(rect.right() - POPUP_INSET, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        text,
        fonts::semibold(15.0),
        theme.key_text,
    );
    paint_focus_ring(&painter, &response, rect, theme);
    let label = memory_slot_recall_label(language, text);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label.clone())
    });
    let response = response.on_hover_text(&label);
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if response.clicked() {
        *action = Some(PopupAction::Recall(index));
    }
    active
}

fn slot_action_row(
    ui: &mut egui::Ui,
    index: usize,
    language: Language,
    theme: &Theme,
    action: &mut Option<PopupAction>,
) {
    let (row_rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), POPUP_ACTION_HEIGHT),
        egui::Sense::hover(),
    );
    let buttons = [("MC", "MC", 0), ("M+", "M+", 1), ("M−", "M-", 2)];
    let gap = 2.0;
    let total = POPUP_ACTION_WIDTH * 3.0 + gap * 2.0;
    let start = row_rect.right() - total;
    for (label, code, slot) in buttons {
        let accessible = memory_slot_action_label(language, code, index + 1);
        let rect = egui::Rect::from_min_size(
            egui::pos2(
                start + slot as f32 * (POPUP_ACTION_WIDTH + gap),
                row_rect.top(),
            ),
            egui::vec2(POPUP_ACTION_WIDTH, POPUP_ACTION_HEIGHT),
        );
        let response = ui.interact(
            rect,
            ui.scope_id().with(("memory-slot-action", index, slot)),
            egui::Sense::click(),
        );
        let fill = if response.is_pointer_button_down_on() {
            theme.function_key_hover
        } else if response.hovered() {
            theme.function_key_background
        } else {
            theme.background
        };
        let painter = ui.painter().clone();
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
            label,
            fonts::semibold(POPUP_ACTION_FONT_SIZE),
            theme.key_text,
        );
        paint_focus_ring(&painter, &response, rect, theme);
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), accessible.clone())
        });
        let response = response.on_hover_text(&accessible);
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if response.clicked() {
            *action = Some(match slot {
                0 => PopupAction::ClearSlot(index),
                1 => PopupAction::AddSlot(index),
                _ => PopupAction::SubtractSlot(index),
            });
        }
    }
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::super::memory::memory_row;
    use super::*;
    use crate::calc::{Calculator, Scientific};

    fn key_event(key: egui::Key) -> egui::Event {
        egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }
    }
    fn pointer_event(pos: egui::Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE }
    }
    fn render(ctx: &egui::Context, host: &mut impl MemoryHost, theme: &Theme, screen: egui::Rect, events: Vec<egui::Event>, capture: bool) -> Option<egui::accesskit::TreeUpdate> {
        let input = egui::RawInput { screen_rect: Some(screen), events, ..egui::RawInput::default() };
        let mut output = ctx.run_ui(input, |ui| memory_row(ui, host, theme));
        output.textures_delta.clear();
        if capture { output.platform_output.accesskit_update.take() } else { None }
    }
    fn click(ctx: &egui::Context, host: &mut impl MemoryHost, theme: &Theme, screen: egui::Rect, pos: egui::Pos2) {
        render(ctx, host, theme, screen, vec![egui::Event::PointerMoved(pos), pointer_event(pos, true)], false);
        render(ctx, host, theme, screen, vec![pointer_event(pos, false)], false);
    }
    fn popup_tree(ctx: &egui::Context, host: &mut impl MemoryHost, theme: &Theme, screen: egui::Rect, anchor: egui::Rect, hover: egui::Pos2) -> egui::accesskit::TreeUpdate {
        let mut render = |events: Vec<egui::Event>, capture: bool| {
            let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..egui::RawInput::default() }, |ui| { memory_popup(ui, anchor, host, theme); });
            output.textures_delta.clear();
            if capture { output.platform_output.accesskit_update.take() } else { None }
        };
        render(vec![egui::Event::PointerMoved(hover)], false);
        render(vec![egui::Event::PointerMoved(hover)], false);
        render(Vec::new(), true).expect("popup accessibility tree")
    }
    fn tree_labels(update: egui::accesskit::TreeUpdate) -> Vec<String> {
        update.nodes.iter().filter_map(|(_, node)| node.label().map(str::to_owned)).collect()
    }
    #[test]
    fn memory_popup_empty_and_slot_labels_follow_language() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        crate::ui::view::set_active_language(&ctx, Language::PtBr);
        let theme = Theme::light();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(350.0, 240.0));
        let anchor = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(350.0, 32.0));
        let mut empty = Calculator::default();
        let update = popup_tree(&ctx, &mut empty, &theme, screen, anchor, egui::pos2(10.0, 90.0));
        assert!(update.nodes.iter().any(|(_, node)| node.role() == egui::Role::Label && node.value() == Some("Não há nada salvo na memória")));
        let mut scientific = Scientific::new();
        for action in [Action::Digit(1), Action::Digit(2), Action::MemoryStore] { scientific.handle(action); }
        let update = popup_tree(&ctx, &mut scientific, &theme, screen, anchor, egui::pos2(10.0, 90.0));
        let labels = tree_labels(update);
        for expected in ["Relembrar memória 12", "Limpar toda a memória", "Limpar memória do slot 1", "Adicionar à memória do slot 1", "Subtrair da memória do slot 1"] {
            assert!(labels.iter().any(|label| label == expected), "{expected}");
        }
    }
    #[test]
    fn memory_popup_opens_reads_scientific_and_recalls_on_click() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let theme = Theme::light();
        let mut scientific = Scientific::new();
        for action in [Action::Digit(1), Action::Digit(2), Action::MemoryStore, Action::Clear, Action::Digit(4), Action::MemoryStore, Action::Clear] { scientific.handle(action); }
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(350.0, 240.0));
        render(&ctx, &mut scientific, &theme, screen, Vec::new(), false);
        let chevron = egui::pos2(320.0, 16.0);
        click(&ctx, &mut scientific, &theme, screen, chevron);
        render(&ctx, &mut scientific, &theme, screen, Vec::new(), false);
        render(&ctx, &mut scientific, &theme, screen, vec![egui::Event::PointerMoved(egui::pos2(10.0, 90.0))], false);
        let update = render(&ctx, &mut scientific, &theme, screen, Vec::new(), true).expect("popup accessibility tree");
        let labels: Vec<String> = update.nodes.iter().filter_map(|(_, node)| node.label().map(str::to_owned)).collect();
        for expected in ["Recall memory 4", "Recall memory 12", "Clear all memory", "Memory clear slot 1", "Memory add slot 1", "Memory subtract slot 1"] {
            assert!(labels.iter().any(|label| label == expected), "{expected}");
        }
        click(&ctx, &mut scientific, &theme, screen, egui::pos2(140.0, 90.0));
        assert_eq!(scientific.display(), "4");
        click(&ctx, &mut scientific, &theme, screen, chevron);
        render(&ctx, &mut scientific, &theme, screen, vec![key_event(egui::Key::Escape)], false);
        render(&ctx, &mut scientific, &theme, screen, Vec::new(), false);
        let update = render(&ctx, &mut scientific, &theme, screen, Vec::new(), true).expect("closed popup tree");
        assert!(!update.nodes.iter().any(|(_, node)| node.label().is_some_and(|label| label.starts_with("Recall memory "))));
    }
    #[test]
    fn memory_popup_recalls_slot_from_keyboard() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let theme = Theme::light();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(350.0, 240.0));
        let anchor = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(350.0, 32.0));
        let mut scientific = Scientific::new();
        for action in [Action::Digit(4), Action::MemoryStore, Action::Clear] { scientific.handle(action); }
        let mut frame = |events| {
            let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..egui::RawInput::default() }, |ui| { memory_popup(ui, anchor, &mut scientific, &theme); });
            output.textures_delta.clear();
        };
        frame(Vec::new()); frame(Vec::new()); frame(vec![key_event(egui::Key::Tab)]);
        frame(vec![key_event(egui::Key::Tab)]); frame(vec![key_event(egui::Key::Enter)]);
        assert_eq!(scientific.display(), "4");
    }
}
