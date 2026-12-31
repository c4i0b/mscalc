use eframe::egui;

use crate::calc::programmer::layout;
use crate::calc::{Programmer, ProgrammerAction};
use crate::i18n::{
    Language, memory_clear_all_action_label, memory_clear_all_label, memory_empty_label,
    memory_slot_action_label, memory_slot_recall_label, programmer_text,
};
use crate::ui::fonts;
use crate::ui::theme::Theme;
use crate::ui::view::widgets::paint_focus_ring;
use crate::ui::view::{BUTTON_CORNER_RADIUS, active_language};

const MENU_WIDTH: f32 = 240.0;
const LIST_MAX_HEIGHT: f32 = 176.0;
const VALUE_HEIGHT: f32 = 27.0;
const ACTION_HEIGHT: f32 = 22.0;
const PER_SLOT_ACTION_WIDTH: f32 = 34.0;
const GLOBAL_HEIGHT: f32 = 24.0;
const FOOTER_HEIGHT: f32 = 26.0;
const FONT_SIZE: f32 = 14.0;
const ACTION_FONT_SIZE: f32 = 12.0;
const INSET: f32 = 6.0;

enum MemoryMenuAction {
    Recall(usize),
    ClearSlot(usize),
    AddSlot(usize),
    SubtractSlot(usize),
    Global(ProgrammerAction),
    ClearAll,
}

pub(super) struct MemoryMenuResult {
    pub close_requested: bool,
}

pub(super) fn memory_menu(
    ui: &mut egui::Ui,
    anchor: egui::Rect,
    programmer: &mut Programmer,
    theme: &Theme,
) -> MemoryMenuResult {
    let slots: Vec<String> = (0..programmer.memory_slots().len())
        .filter_map(|index| programmer.memory_slot_text(index))
        .collect();
    let language = active_language(ui.ctx());
    let empty = memory_empty_label(language);
    let screen = ui.ctx().content_rect();
    let width = MENU_WIDTH.min((screen.width() - 8.0).max(120.0));
    let x = anchor.left().clamp(
        screen.left() + 4.0,
        (screen.right() - width - 4.0).max(screen.left() + 4.0),
    );
    let mut action = None;
    let area = egui::Area::new(egui::Id::unique("programmer-memory-menu"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(x, anchor.bottom() + 2.0))
        .show(ui.ctx(), |ui| {
            egui::Frame::new()
                .fill(theme.background)
                .stroke(egui::Stroke::new(1.0, theme.border))
                .corner_radius(egui::CornerRadius::same(BUTTON_CORNER_RADIUS))
                .inner_margin(egui::Margin::same(4))
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing = egui::vec2(0.0, 2.0);
                    if slots.is_empty() {
                        empty_row(ui, empty, theme);
                    } else {
                        let scroll_id = crate::ui::view::widgets::scroll_session_id(
                            ui.ctx(),
                            "programmer-memory-menu-scroll",
                        );
                        egui::ScrollArea::vertical()
                            .id_salt(scroll_id)
                            .max_height(LIST_MAX_HEIGHT)
                            .show(ui, |ui| {
                                for (index, text) in slots.iter().enumerate() {
                                    slot_value_row(ui, index, text, language, theme, &mut action);
                                    slot_action_row(ui, index, language, theme, &mut action);
                                    ui.add_space(2.0);
                                }
                            });
                    }
                    global_row(ui, language, !slots.is_empty(), theme, &mut action);
                    if !slots.is_empty()
                        && full_width_button(
                            ui,
                            FOOTER_HEIGHT,
                            memory_clear_all_label(language),
                            memory_clear_all_action_label(language),
                            theme,
                        )
                    {
                        action = Some(MemoryMenuAction::ClearAll);
                    }
                });
        });
    let mut close = false;
    if let Some(action) = action {
        match action {
            MemoryMenuAction::Recall(index) => {
                programmer.recall_memory_slot(index);
                close = true;
            }
            MemoryMenuAction::ClearSlot(index) => {
                programmer.clear_memory_slot(index);
                close = !programmer.has_memory();
            }
            MemoryMenuAction::AddSlot(index) => programmer.memory_add_slot(index),
            MemoryMenuAction::SubtractSlot(index) => programmer.memory_subtract_slot(index),
            MemoryMenuAction::Global(action) => {
                programmer.handle(action);
                close = true;
            }
            MemoryMenuAction::ClearAll => {
                programmer.handle(ProgrammerAction::MemoryClear);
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
    MemoryMenuResult {
        close_requested: close || outside || escape,
    }
}

fn empty_row(ui: &mut egui::Ui, label: &str, theme: &Theme) {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), VALUE_HEIGHT),
        egui::Sense::hover(),
    );
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        fonts::semibold(ACTION_FONT_SIZE),
        theme.expression_text,
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), label));
}

fn slot_value_row(
    ui: &mut egui::Ui,
    index: usize,
    text: &str,
    language: Language,
    theme: &Theme,
    action: &mut Option<MemoryMenuAction>,
) {
    let size = egui::vec2(ui.available_width(), VALUE_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if response.hovered() || response.is_pointer_button_down_on() {
        ui.painter().rect_filled(
            rect,
            egui::CornerRadius::same(BUTTON_CORNER_RADIUS),
            theme.function_key_background,
        );
    }
    let painter = ui.painter().clone();
    let clipped = painter.with_clip_rect(rect.shrink2(egui::vec2(INSET, 0.0)));
    clipped.text(
        egui::pos2(rect.right() - INSET, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        text,
        fonts::semibold(FONT_SIZE),
        theme.key_text,
    );
    paint_focus_ring(&painter, &response, rect, theme);
    let label = memory_slot_recall_label(language, text);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label.clone())
    });
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if response.clicked() {
        *action = Some(MemoryMenuAction::Recall(index));
    }
}

fn slot_action_row(
    ui: &mut egui::Ui,
    index: usize,
    language: Language,
    theme: &Theme,
    action: &mut Option<MemoryMenuAction>,
) {
    let (row_rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), ACTION_HEIGHT),
        egui::Sense::hover(),
    );
    let buttons = [("MC", "MC", 0), ("M+", "M+", 1), ("M−", "M-", 2)];
    let gap = 2.0;
    let total = PER_SLOT_ACTION_WIDTH * 3.0 + gap * 2.0;
    let start = row_rect.right() - total;
    for (label, code, slot) in buttons {
        let accessible = memory_slot_action_label(language, code, index + 1);
        let rect = egui::Rect::from_min_size(
            egui::pos2(
                start + slot as f32 * (PER_SLOT_ACTION_WIDTH + gap),
                row_rect.top(),
            ),
            egui::vec2(PER_SLOT_ACTION_WIDTH, ACTION_HEIGHT),
        );
        let id = ui.scope_id().with(("programmer-memory-slot", index, slot));
        if action_button(ui, id, rect, label, &accessible, true, theme) {
            *action = Some(match slot {
                0 => MemoryMenuAction::ClearSlot(index),
                1 => MemoryMenuAction::AddSlot(index),
                _ => MemoryMenuAction::SubtractSlot(index),
            });
        }
    }
}

fn global_row(
    ui: &mut egui::Ui,
    language: crate::i18n::Language,
    has_memory: bool,
    theme: &Theme,
    action: &mut Option<MemoryMenuAction>,
) {
    let (row_rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), GLOBAL_HEIGHT),
        egui::Sense::hover(),
    );
    let options = layout::MEMORY_OPTIONS;
    let gap = 2.0;
    let button_w =
        ((row_rect.width() - gap * (options.len() - 1) as f32) / options.len() as f32).max(0.0);
    for (index, (label, value)) in options.iter().enumerate() {
        let rect = egui::Rect::from_min_size(
            egui::pos2(
                row_rect.left() + index as f32 * (button_w + gap),
                row_rect.top(),
            ),
            egui::vec2(button_w, row_rect.height()),
        );
        let memory_action = value.action();
        let enabled = match memory_action {
            ProgrammerAction::MemoryClear | ProgrammerAction::MemoryRecall => has_memory,
            _ => true,
        };
        let display = if *label == "M-" { "M−" } else { label };
        let accessible = programmer_text(language, layout::option_accessible_label(label));
        let id = ui.scope_id().with(("programmer-memory-global", index));
        if action_button(ui, id, rect, display, accessible, enabled, theme) {
            *action = Some(MemoryMenuAction::Global(memory_action));
        }
    }
}

fn full_width_button(
    ui: &mut egui::Ui,
    height: f32,
    accessible: &str,
    label: &str,
    theme: &Theme,
) -> bool {
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height),
        egui::Sense::hover(),
    );
    let id = ui.scope_id().with(("programmer-memory-footer", label));
    action_button(ui, id, rect, label, accessible, true, theme)
}

fn action_button(
    ui: &mut egui::Ui,
    id: egui::Id,
    rect: egui::Rect,
    label: &str,
    accessible: &str,
    enabled: bool,
    theme: &Theme,
) -> bool {
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let response = ui.interact(rect, id, sense);
    let fill = if !enabled {
        theme.background
    } else if response.is_pointer_button_down_on() {
        theme.function_key_hover
    } else if response.hovered() {
        theme.function_key_background
    } else {
        theme.background
    };
    let text = if enabled {
        theme.key_text
    } else {
        theme.disabled_text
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
        fonts::semibold(ACTION_FONT_SIZE),
        text,
    );
    if enabled {
        paint_focus_ring(&painter, &response, rect, theme);
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, accessible));
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    enabled && response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::{Base, BitWidth};

    fn key_event(key: egui::Key) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    fn populated() -> Programmer {
        let mut programmer = Programmer::new();
        for action in [
            ProgrammerAction::SetWidth(BitWidth::Byte),
            ProgrammerAction::SetBase(Base::Hex),
            ProgrammerAction::Digit(1),
            ProgrammerAction::MemoryStore,
            ProgrammerAction::Clear,
            ProgrammerAction::Digit(2),
            ProgrammerAction::MemoryStore,
            ProgrammerAction::Clear,
        ] {
            programmer.handle(action);
        }
        programmer
    }

    fn frame(
        ctx: &egui::Context,
        programmer: &mut Programmer,
        events: Vec<egui::Event>,
    ) -> Option<egui::accesskit::TreeUpdate> {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(360.0, 540.0));
        let anchor = egui::Rect::from_min_size(egui::pos2(100.0, 20.0), egui::vec2(48.0, 20.0));
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..egui::RawInput::default()
            },
            |ui| {
                let _ = memory_menu(ui, anchor, programmer, &Theme::light());
            },
        );
        output.textures_delta.clear();
        output.platform_output.accesskit_update.take()
    }

    #[test]
    fn localized_slots_footer_and_keyboard_recall() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        crate::ui::view::set_active_language(&ctx, Language::PtBr);
        let mut programmer = populated();
        frame(&ctx, &mut programmer, Vec::new());
        let update = frame(&ctx, &mut programmer, Vec::new()).expect("tree");
        let labels: Vec<&str> = update.nodes.iter().filter_map(|(_, n)| n.label()).collect();
        for expected in [
            "Relembrar memória 2",
            "Limpar memória do slot 1",
            "Adicionar à memória do slot 1",
            "Subtrair da memória do slot 1",
            "Limpar toda a memória",
            "Limpar memória",
            "Armazenar na memória",
        ] {
            assert!(labels.contains(&expected), "missing {expected}");
        }
        frame(&ctx, &mut programmer, vec![key_event(egui::Key::Tab)]);
        frame(&ctx, &mut programmer, vec![key_event(egui::Key::Enter)]);
        assert_eq!(programmer.display(), "2");
    }

    #[test]
    fn escape_closes_memory_menu_without_changing_display() {
        let ctx = egui::Context::default();
        let mut programmer = populated();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(360.0, 540.0));
        let anchor = egui::Rect::from_min_size(egui::pos2(100.0, 20.0), egui::vec2(48.0, 20.0));
        let mut result = MemoryMenuResult {
            close_requested: false,
        };
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                events: vec![key_event(egui::Key::Escape)],
                ..egui::RawInput::default()
            },
            |ui| {
                result = memory_menu(ui, anchor, &mut programmer, &Theme::light());
            },
        );
        output.textures_delta.clear();
        assert!(result.close_requested);
        assert_eq!(programmer.display(), "0");
    }
}
