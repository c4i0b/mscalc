use super::{
    accessibility::{history_entry_accessible_label, memory_accessible_label, paint_focus_ring},
    scroll_session_id,
};
use crate::calc::{Action, Calculator, Scientific, calculator::HistoryEntry};
use crate::i18n::{
    Language, history_clear_all_label, history_copy_action_label, history_copy_label,
    history_delete_action_label, history_delete_label, history_empty_label, history_label,
    history_recall_label, memory_control_label, memory_list_label,
};
use crate::ui::view::{
    BUTTON_CORNER_RADIUS, MEMORY_FONT_SIZE, MEMORY_ROW_HEIGHT, TOP_BAR_HEIGHT, active_language,
    standard,
};
use crate::ui::{fonts, theme::Theme};
use eframe::egui;
use rust_decimal::Decimal;

pub(in crate::ui::view) trait MemoryHost {
    fn memory_slots(&self) -> &[Decimal];
    fn has_memory(&self) -> bool;
    fn memory_slot_text(&self, index: usize) -> Option<String>;
    fn handle_memory_action(&mut self, action: Action);
    fn recall_memory_slot(&mut self, index: usize);
    fn memory_add_slot(&mut self, index: usize);
    fn memory_subtract_slot(&mut self, index: usize);
    fn clear_memory_slot(&mut self, index: usize);
}

#[rustfmt::skip]
macro_rules! impl_memory_host {
    ($ty:ty) => {
        impl MemoryHost for $ty {
            fn memory_slots(&self) -> &[Decimal] { <$ty>::memory_slots(self) }
            fn has_memory(&self) -> bool { <$ty>::has_memory(self) }
            fn memory_slot_text(&self, index: usize) -> Option<String> { <$ty>::memory_slot_text(self, index) }
            fn handle_memory_action(&mut self, action: Action) { self.handle(action); }
            fn recall_memory_slot(&mut self, index: usize) { <$ty>::recall_memory_slot(self, index); }
            fn memory_add_slot(&mut self, index: usize) { <$ty>::memory_add_slot(self, index); }
            fn memory_subtract_slot(&mut self, index: usize) { <$ty>::memory_subtract_slot(self, index); }
            fn clear_memory_slot(&mut self, index: usize) { <$ty>::clear_memory_slot(self, index); }
        }
    };
}

impl_memory_host!(Calculator);
impl_memory_host!(Scientific);

pub(in crate::ui::view) trait HistoryHost {
    fn history_entries(&self) -> &[HistoryEntry];
    fn recall_history(&mut self, index: usize);
    fn history_copy_text(&self, index: usize) -> Option<String> {
        self.history_entries()
            .get(index)
            .map(|entry| entry.result.clone())
    }
    fn delete_history_entry(&mut self, _index: usize) {}
    fn clear_history(&mut self) {}
}

#[rustfmt::skip]
macro_rules! impl_history_host {
    ($ty:ty $(, delete = $delete:path)?) => {
        impl HistoryHost for $ty {
            fn history_entries(&self) -> &[HistoryEntry] { self.history() }
            fn recall_history(&mut self, index: usize) { <$ty>::recall_history(self, index); }
            $(fn delete_history_entry(&mut self, index: usize) { $delete(self, index); })?
            fn clear_history(&mut self) { <$ty>::clear_history(self); }
        }
    };
}

impl_history_host!(Calculator, delete = Calculator::delete_history_entry);
impl_history_host!(Scientific, delete = Scientific::delete_history_entry);

fn popup_state_id() -> egui::Id {
    egui::Id::unique("memory-list-popup-open")
}

fn popup_open(ui: &egui::Ui) -> bool {
    ui.data(|data| data.get_temp(popup_state_id()).unwrap_or(false))
}

fn set_popup_open(ui: &egui::Ui, open: bool) {
    ui.data_mut(|data| data.insert_temp(popup_state_id(), open));
}

#[rustfmt::skip]
pub(super) fn trash_button(ui: &mut egui::Ui, size: egui::Vec2, enabled: bool, accessible: &str, theme: &Theme) -> egui::Response {
    let sense = if enabled { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    if enabled && (response.hovered() || response.is_pointer_button_down_on()) {
        let fill = if response.is_pointer_button_down_on() { theme.function_key_hover } else { theme.function_key_background };
        ui.painter().rect_filled(rect, egui::CornerRadius::same(BUTTON_CORNER_RADIUS), fill);
    }
    let color = if enabled { theme.key_text } else { theme.disabled_text };
    let painter = ui.painter();
    let c = rect.center();
    let stroke = egui::Stroke::new(1.4, color);
    for ((x1, y1), (x2, y2)) in [((c.x - 7.0, c.y - 4.0), (c.x + 7.0, c.y - 4.0)), ((c.x - 2.0, c.y - 4.0), (c.x - 2.0, c.y - 6.0)), ((c.x + 2.0, c.y - 4.0), (c.x + 2.0, c.y - 6.0))] {
        painter.line_segment([egui::pos2(x1, y1), egui::pos2(x2, y2)], stroke);
    }
    painter.rect_stroke(egui::Rect::from_min_max(egui::pos2(c.x - 6.0, c.y - 3.0), egui::pos2(c.x + 6.0, c.y + 7.0)), egui::CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
    if enabled { paint_focus_ring(painter, &response, rect, theme); }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, accessible));
    let response = response.on_hover_text(accessible);
    if enabled && response.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    response
}

fn memory_cell(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    id: egui::Id,
    label: &str,
    accessible: &str,
    enabled: bool,
    theme: &Theme,
) -> egui::Response {
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let response = ui.interact(rect, id, sense);
    let pressed = enabled && response.is_pointer_button_down_on();
    if enabled && (response.hovered() || pressed) {
        let fill = if pressed {
            theme.function_key_hover
        } else {
            theme.function_key_background
        };
        ui.painter().rect_filled(
            rect.shrink2(egui::vec2(3.0, 2.0)),
            egui::CornerRadius::same(BUTTON_CORNER_RADIUS),
            fill,
        );
    }
    let color = if enabled {
        theme.key_text
    } else {
        theme.disabled_text
    };
    let painter = ui.painter().clone();
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        fonts::semibold(MEMORY_FONT_SIZE),
        color,
    );
    if enabled {
        paint_focus_ring(&painter, &response, rect, theme);
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, accessible));
    let response = response.on_hover_text(accessible);
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

pub(in crate::ui::view) fn memory_row<T: MemoryHost>(
    ui: &mut egui::Ui,
    calculator: &mut T,
    theme: &Theme,
) {
    let language = active_language(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), MEMORY_ROW_HEIGHT),
        egui::Sense::hover(),
    );
    let slots = standard::MEMORY_GRID.len() + 1;
    let slot_width = rect.width() / slots as f32;
    for (index, spec) in standard::MEMORY_GRID.iter().enumerate() {
        let slot = egui::Rect::from_min_size(
            egui::pos2(rect.left() + index as f32 * slot_width, rect.top()),
            egui::vec2(slot_width, rect.height()),
        );
        let enabled = !matches!(spec.action, Action::MemoryClear | Action::MemoryRecall)
            || calculator.has_memory();
        let label = if spec.label == "M-" {
            "M−"
        } else {
            spec.label
        };
        let accessible = match language {
            Language::En => memory_accessible_label(spec.label),
            _ => memory_control_label(language, spec.label),
        };
        let response = memory_cell(
            ui,
            slot,
            ui.scope_id().with(("memory", spec.label)),
            label,
            accessible,
            enabled,
            theme,
        );
        if enabled && response.clicked() {
            calculator.handle_memory_action(spec.action);
        }
    }
    let overflow = egui::Rect::from_min_size(
        egui::pos2(
            rect.left() + standard::MEMORY_GRID.len() as f32 * slot_width,
            rect.top(),
        ),
        egui::vec2(slot_width, rect.height()),
    );
    let has_memory = calculator.has_memory();
    let mut open = popup_open(ui);
    let response = memory_cell(
        ui,
        overflow,
        ui.scope_id().with("memory-overflow"),
        "M",
        memory_list_label(language),
        has_memory,
        theme,
    );
    if open {
        ui.painter().rect_filled(
            overflow.shrink2(egui::vec2(3.0, 2.0)),
            egui::CornerRadius::same(BUTTON_CORNER_RADIUS),
            theme.function_key_hover,
        );
        ui.painter().text(
            overflow.center(),
            egui::Align2::CENTER_CENTER,
            "M",
            fonts::semibold(MEMORY_FONT_SIZE),
            theme.key_text,
        );
    }
    let c = overflow.center();
    let chevron_color = if has_memory {
        theme.key_text
    } else {
        theme.disabled_text
    };
    let chevron = egui::Stroke::new(1.4, chevron_color);
    ui.painter().line_segment(
        [
            egui::pos2(c.x + 6.0, c.y - 1.5),
            egui::pos2(c.x + 9.0, c.y + 1.5),
        ],
        chevron,
    );
    ui.painter().line_segment(
        [
            egui::pos2(c.x + 12.0, c.y - 1.5),
            egui::pos2(c.x + 9.0, c.y + 1.5),
        ],
        chevron,
    );
    if has_memory && response.clicked() {
        open = !open;
    }
    if !has_memory {
        open = false;
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::Button,
            has_memory,
            open,
            memory_list_label(language),
        )
    });
    if open && super::memory_popup::memory_popup(ui, rect, calculator, theme) {
        open = false;
    }
    set_popup_open(ui, open);
}

const HISTORY_ROW_HEIGHT: f32 = 50.0;
const HISTORY_ACTION_WIDTH: f32 = 52.0;

#[derive(Clone, Copy)]
enum HistoryAction {
    Recall(usize),
    Copy(usize),
    Delete(usize),
    ClearAll,
}

fn apply_history_action<T: HistoryHost>(
    ctx: &egui::Context,
    calculator: &mut T,
    action: HistoryAction,
) {
    match action {
        HistoryAction::Recall(index) => calculator.recall_history(index),
        HistoryAction::Copy(index) => {
            if let Some(text) = calculator.history_copy_text(index) {
                ctx.copy_text(text);
            }
        }
        HistoryAction::Delete(index) => calculator.delete_history_entry(index),
        HistoryAction::ClearAll => calculator.clear_history(),
    }
}

fn history_action_closes_panel(action: HistoryAction) -> bool {
    matches!(action, HistoryAction::Recall(_))
}

#[rustfmt::skip]
fn flat_button(
    ui: &mut egui::Ui, size: egui::Vec2, label: &str, accessible: String, theme: &Theme,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let fill = if response.is_pointer_button_down_on() { theme.function_key_hover }
        else if response.hovered() { theme.function_key_background } else { theme.background };
    let painter = ui.painter();
    painter.rect(rect, egui::CornerRadius::same(BUTTON_CORNER_RADIUS), fill,
        egui::Stroke::new(1.0, theme.border), egui::StrokeKind::Inside);
    painter.text(rect.center(), egui::Align2::CENTER_CENTER, label,
        fonts::semibold(11.0), theme.key_text);
    paint_focus_ring(painter, &response, rect, theme);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), accessible.clone()));
    if response.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    response
}

#[rustfmt::skip]
fn history_entry_row(ui: &mut egui::Ui, index: usize, entry: &HistoryEntry, language: Language, theme: &Theme) -> Option<HistoryAction> {
    let mut action = None;
    let text = entry.text();
    let expression = entry.expression.trim_end_matches('=').trim_end();
    let entry_width = (ui.available_width() - HISTORY_ACTION_WIDTH * 2.0 - 8.0).max(60.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(4.0, 0.0);
        let (rect, recall) = ui.allocate_exact_size(egui::vec2(entry_width, HISTORY_ROW_HEIGHT), egui::Sense::click());
        if recall.hovered() || recall.is_pointer_button_down_on() {
            let fill = if recall.is_pointer_button_down_on() { theme.function_key_hover } else { theme.function_key_background };
            ui.painter().rect_filled(rect, egui::CornerRadius::same(BUTTON_CORNER_RADIUS), fill);
        }
        let painter = ui.painter().clone();
        let clip = painter.with_clip_rect(rect.shrink2(egui::vec2(8.0, 2.0)));
        clip.text(egui::pos2(rect.left() + 8.0, rect.top() + 15.0), egui::Align2::LEFT_CENTER, expression, egui::FontId::proportional(11.0), theme.expression_text);
        clip.text(egui::pos2(rect.left() + 8.0, rect.bottom() - 15.0), egui::Align2::LEFT_CENTER, &entry.result, fonts::semibold(16.0), theme.key_text);
        paint_focus_ring(&painter, &recall, rect, theme);
        let accessible = match language {
            Language::En => history_entry_accessible_label(expression, &entry.result),
            _ => history_recall_label(language, expression, &entry.result),
        };
        recall.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), accessible.clone()));
        if recall.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if recall.clicked() { action = Some(HistoryAction::Recall(index)); }
        let size = egui::vec2(HISTORY_ACTION_WIDTH, HISTORY_ROW_HEIGHT);
        let copy = flat_button(ui, size, history_copy_label(language), history_copy_action_label(language, &entry.result), theme);
        if copy.clicked() { action = Some(HistoryAction::Copy(index)); }
        let delete = flat_button(ui, size, history_delete_label(language), history_delete_action_label(language, &text), theme);
        if delete.clicked() { action = Some(HistoryAction::Delete(index)); }
    });
    action
}

fn history_panel_dismiss(just_opened: bool, clicked_outside: bool, escape: bool) -> bool {
    escape || (!just_opened && clicked_outside)
}

#[rustfmt::skip]
pub(in crate::ui::view) fn history_panel<T: HistoryHost>(ui: &mut egui::Ui, calculator: &mut T, theme: &Theme) -> bool {
    let language = active_language(ui.ctx());
    let entries = calculator.history_entries().to_vec();
    let screen = ui.ctx().content_rect();
    let width = (screen.width() - 16.0).max(200.0);
    let x = screen.left() + (screen.width() - width) / 2.0;
    let y = screen.top() + TOP_BAR_HEIGHT + 8.0;
    let inner_width = width - 16.0;
    let max_height = (screen.bottom() - y - 108.0).clamp(80.0, 420.0);
    let backdrop = egui::Rect::from_min_max(egui::pos2(screen.left(), screen.top() + TOP_BAR_HEIGHT), screen.max);
    let _ = egui::Area::new(egui::Id::unique("history-backdrop")).order(egui::Order::Middle).fixed_pos(backdrop.min).show(ui.ctx(), |ui| {
        let (_, response) = ui.allocate_exact_size(backdrop.size(), egui::Sense::click());
        ui.painter().rect_filled(backdrop, egui::CornerRadius::ZERO, egui::Color32::from_black_alpha(64));
        response
    });
    let mut action = None;
    let area = egui::Area::new(egui::Id::unique("history-panel")).order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(x, y)).movable(false).show(ui.ctx(), |ui| {
            egui::Frame::new().fill(theme.background).stroke(egui::Stroke::new(1.0, theme.border))
                .corner_radius(egui::CornerRadius::same(BUTTON_CORNER_RADIUS))
                .inner_margin(egui::Margin::same(8)).show(ui, |ui| {
                    ui.set_width(inner_width);
                    ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(history_label(language)).size(14.0).color(theme.display_text));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let clear = trash_button(ui, egui::vec2(28.0, 24.0), !entries.is_empty(), history_clear_all_label(language), theme);
                            if !entries.is_empty() && clear.clicked() { action = Some(HistoryAction::ClearAll); }
                        });
                    });
                    ui.separator();
                    if entries.is_empty() {
                        ui.add_space(12.0);
                        ui.label(history_empty_label(language));
                        ui.add_space(12.0);
                        return;
                    }
                    let scroll_id = scroll_session_id(ui.ctx(), "history-panel-scroll");
                    egui::ScrollArea::vertical()
                        .id_salt(scroll_id)
                        .max_height(max_height)
                        .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(0.0, 4.0);
                        for (index, entry) in entries.iter().enumerate() {
                            if let Some(selected) = history_entry_row(ui, index, entry, language, theme) {
                                action = Some(selected);
                            }
                        }
                    });
                });
        });
    let mut close_after = false;
    if let Some(action) = action {
        close_after = history_action_closes_panel(action);
        apply_history_action(ui.ctx(), calculator, action);
    }
    let frame_id = egui::Id::unique("history-panel-last-frame");
    let previous_frame = ui.data(|data| data.get_temp::<u64>(frame_id));
    let frame = ui.ctx().cumulative_frame_nr();
    ui.data_mut(|data| data.insert_temp(frame_id, frame));
    let panel_rect = area.response.rect;
    let clicked_outside = ui.input(|input| {
        input.pointer.any_click() && input.pointer.interact_pos().is_some_and(|pos| !panel_rect.contains(pos))
    });
    let escape = ui.input(|input| input.key_pressed(egui::Key::Escape));
    !close_after && !history_panel_dismiss(previous_frame != Some(frame.saturating_sub(1)), clicked_outside, escape)
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    fn key_event(key: egui::Key) -> egui::Event { egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE } }
    fn labels(ctx: &egui::Context, build: impl FnMut(&mut egui::Ui)) -> Vec<String> {
        ctx.enable_accesskit();
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(360.0, 540.0))), ..Default::default() };
        let mut output = ctx.run_ui(input, build);
        let update = output.platform_output.accesskit_update.take().expect("accesskit tree update");
        output.textures_delta.clear();
        update.nodes.iter().filter_map(|(_, node)| node.label().or(node.value()).map(str::to_owned)).collect()
    }
    #[test]
    fn memory_row_is_accessible_and_keyboard_activatable() {
        let ctx = egui::Context::default();
        let theme = Theme::light();
        let mut calculator = Calculator::default();
        let names = labels(&ctx, |ui| memory_row(ui, &mut calculator, &theme));
        for label in ["Memory clear", "Memory recall", "Memory add", "Memory subtract", "Memory store"] { assert!(names.iter().any(|name| name == label), "missing {label}"); }
        calculator.handle(Action::Digit(5)); calculator.handle(Action::MemoryStore);
        let mut frame = |events| { let mut output = ctx.run_ui(egui::RawInput { events, ..egui::RawInput::default() }, |ui| memory_row(ui, &mut calculator, &theme)); output.textures_delta.clear(); };
        frame(Vec::new()); frame(vec![key_event(egui::Key::Tab)]); frame(vec![key_event(egui::Key::Enter)]);
        assert!(!calculator.has_memory(), "MC should activate from keyboard");
    }
    #[test]
    fn history_panel_actions_accessibility_and_dismiss() {
        let ctx = egui::Context::default();
        let theme = Theme::light();
        let mut scientific = Scientific::new();
        for action in [Action::Digit(6), Action::Add, Action::Digit(7), Action::Equals] { scientific.handle(action); }
        let _ = labels(&ctx, |ui| { history_panel(ui, &mut scientific, &theme); });
        let names = labels(&ctx, |ui| { history_panel(ui, &mut scientific, &theme); });
        for label in ["Recall 6 + 7 = 13", "Copy 13", "Delete 6 + 7 = 13", "Clear all"] { assert!(names.iter().any(|name| name == label), "missing {label}"); }
        scientific.handle(Action::ClearHistory);
        let empty = labels(&ctx, |ui| { history_panel(ui, &mut scientific, &theme); });
        assert!(empty.iter().any(|label| label == "There’s no history yet."));
        let mut calculator = Calculator::default();
        for action in [Action::Digit(2), Action::Add, Action::Digit(3), Action::Equals] { calculator.handle(action); }
        let mut copied = None;
        let mut output = ctx.run_ui(egui::RawInput::default(), |_| { apply_history_action(&ctx, &mut calculator, HistoryAction::Copy(0)); });
        for command in &output.platform_output.commands { if let egui::OutputCommand::CopyText(text) = command { copied = Some(text.clone()); } }
        output.textures_delta.clear();
        assert_eq!(copied.as_deref(), Some("5"));
        assert_eq!(calculator.history_entry_result(0).as_deref(), Some("5"));
        for (actual, expected) in [(history_copy_label(Language::PtBr), "Copiar"), (history_delete_label(Language::PtBr), "Excluir"), (history_clear_all_label(Language::PtBr), "Limpar tudo")] { assert_eq!(actual, expected); }
        assert!(history_panel_dismiss(false, true, false));
        assert!(history_panel_dismiss(false, false, true));
        assert!(!history_panel_dismiss(true, true, false));
        assert!(history_panel_dismiss(true, false, true));
        let mut open = false;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| open = history_panel(ui, &mut calculator, &theme));
        output.textures_delta.clear();
        assert!(open);
        let escape = egui::RawInput { events: vec![key_event(egui::Key::Escape)], ..egui::RawInput::default() };
        let mut output = ctx.run_ui(escape, |ui| open = history_panel(ui, &mut calculator, &theme));
        output.textures_delta.clear();
        assert!(!open);
        calculator.recall_history(0); assert_eq!(calculator.display(), "5"); assert_eq!(calculator.expression(), "2 + 3 =");
        apply_history_action(&ctx, &mut calculator, HistoryAction::Delete(0));
        assert!(calculator.history().is_empty());
        apply_history_action(&ctx, &mut calculator, HistoryAction::ClearAll);
        assert!(calculator.history().is_empty());
        assert!(history_action_closes_panel(HistoryAction::Recall(0)));
        assert!(!history_action_closes_panel(HistoryAction::Copy(0)));
    }
}
