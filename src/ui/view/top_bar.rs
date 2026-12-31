use eframe::egui;

use crate::i18n::{history_label, menu_label};

pub(super) use super::widgets::{MenuContext, TopBarResponse, TopBarState};
use super::widgets::{
    mode_menu, navigation_title, paint_focus_ring, paint_history_icon, paint_menu_icon, title_font,
};
use super::{BUTTON_CORNER_RADIUS, Mode, TOP_BAR_HEIGHT};

const HEADER_TITLE_LEFT_INSET: f32 = 48.0;
const TOP_BAR_MENU_CENTER_X: f32 = 22.0;
const TOP_BAR_HISTORY_CENTER_INSET: f32 = 20.0;
const ICON_BUTTON_HIT: f32 = 32.0;

pub(super) fn menu_button_id() -> egui::Id {
    egui::Id::unique("calculator-mode-menu-button")
}

pub(super) fn top_bar_with_state(
    ui: &mut egui::Ui,
    mode: &mut Mode,
    show_history: &mut bool,
    show_settings: &mut bool,
    state: &mut TopBarState,
    context: MenuContext<'_>,
) -> TopBarResponse {
    let MenuContext {
        unit_category,
        language,
        theme,
    } = context;
    let mut response = TopBarResponse::default();
    let height = TOP_BAR_HEIGHT;
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let painter = ui.painter().clone();
    let center_y = rect.center().y;

    let menu_center = egui::pos2(rect.left() + TOP_BAR_MENU_CENTER_X, center_y);
    let menu_hit =
        egui::Rect::from_center_size(menu_center, egui::vec2(ICON_BUTTON_HIT, ICON_BUTTON_HIT));
    let menu_response = ui.interact(menu_hit, menu_button_id(), egui::Sense::click());
    if state.show_mode_menu || menu_response.hovered() {
        painter.rect_filled(
            menu_hit,
            egui::CornerRadius::same(BUTTON_CORNER_RADIUS),
            theme.function_key_background,
        );
    }
    let menu_color = if state.show_mode_menu {
        theme.accent
    } else {
        theme.key_text
    };
    paint_menu_icon(&painter, menu_center, menu_color);
    paint_focus_ring(&painter, &menu_response, menu_hit, theme);
    let menu_name = menu_label(language);
    menu_response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::Button,
            ui.is_enabled(),
            state.show_mode_menu,
            menu_name,
        )
    });
    if menu_response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let menu_response = menu_response.on_hover_text(menu_name);
    if menu_response.clicked() {
        state.show_mode_menu = !state.show_mode_menu;
    }

    let title = navigation_title(*mode, unit_category, language);
    let title_galley = painter.layout_no_wrap(title.to_owned(), title_font(), theme.key_text);
    let title_size = title_galley.size();
    let title_x = rect.left() + HEADER_TITLE_LEFT_INSET;
    let title_rect = egui::Rect::from_min_size(
        egui::pos2(title_x - 2.0, rect.top() + 4.0),
        egui::vec2(title_size.x + 4.0, height - 8.0),
    );
    let title_response = ui.interact(
        title_rect,
        ui.scope_id().with("mode-title"),
        egui::Sense::focusable_noninteractive(),
    );
    painter.galley(
        egui::pos2(title_x, center_y - title_size.y / 2.0),
        title_galley,
        theme.key_text,
    );
    paint_focus_ring(&painter, &title_response, title_rect, theme);
    title_response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Heading, ui.is_enabled(), title));

    if matches!(*mode, Mode::Standard | Mode::Scientific) {
        let center = egui::pos2(rect.right() - TOP_BAR_HISTORY_CENTER_INSET, center_y);
        let hit =
            egui::Rect::from_center_size(center, egui::vec2(ICON_BUTTON_HIT, ICON_BUTTON_HIT));
        let history_response =
            ui.interact(hit, ui.scope_id().with("history"), egui::Sense::click());
        if history_response.hovered() {
            painter.rect_filled(
                hit,
                egui::CornerRadius::same(BUTTON_CORNER_RADIUS),
                theme.function_key_background,
            );
        }
        let color = if *show_history {
            theme.accent
        } else {
            theme.key_text
        };
        paint_history_icon(&painter, center, color);
        paint_focus_ring(&painter, &history_response, hit, theme);
        let history_name = history_label(language);
        history_response.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::Role::Button,
                ui.is_enabled(),
                *show_history,
                history_name,
            )
        });
        if history_response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let history_response = history_response.on_hover_text(history_name);
        if history_response.clicked() {
            *show_history = !*show_history;
            response.history_changed = true;
        }
    }

    if state.show_mode_menu {
        let menu_result = mode_menu(
            ui,
            rect,
            menu_hit,
            *mode,
            *show_settings,
            MenuContext {
                unit_category,
                language,
                theme,
            },
        );
        if let Some(option) = menu_result.selected_mode {
            if *mode != option {
                *mode = option;
                response.mode_changed = true;
            }
            state.show_mode_menu = false;
        }
        if let Some(category) = menu_result.selected_category {
            if *mode != Mode::Unit {
                *mode = Mode::Unit;
                response.mode_changed = true;
            }
            response.unit_category_changed = Some(category);
            state.show_mode_menu = false;
        }
        if menu_result.settings_clicked {
            *show_settings = !*show_settings;
            response.settings_changed = true;
            state.show_mode_menu = false;
        }
        if menu_result.close_requested {
            state.show_mode_menu = false;
        }
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::UnitCategory;
    use crate::i18n::{Language, unit_category_label};
    use crate::ui::theme::Theme;
    use crate::ui::view::{CALCULATOR_MODES, TOP_BAR_MODES};

    struct Harness {
        ctx: egui::Context,
        mode: Mode,
        show_history: bool,
        show_settings: bool,
        state: TopBarState,
    }

    impl Harness {
        fn new() -> Self {
            Self {
                ctx: egui::Context::default(),
                mode: Mode::Standard,
                show_history: false,
                show_settings: false,
                state: TopBarState::default(),
            }
        }

        fn step(&mut self, events: Vec<egui::Event>) -> TopBarResponse {
            let Self {
                ctx,
                mode,
                show_history,
                show_settings,
                state,
            } = self;
            let input = egui::RawInput {
                events,
                ..egui::RawInput::default()
            };
            let mut response = TopBarResponse::default();
            let mut output = ctx.run_ui(input, |ui| {
                response = top_bar_with_state(
                    ui,
                    mode,
                    show_history,
                    show_settings,
                    state,
                    MenuContext {
                        unit_category: UnitCategory::Volume,
                        language: Language::En,
                        theme: &Theme::light(),
                    },
                );
            });
            output.textures_delta.clear();
            response
        }

        fn tree(&mut self) -> egui::accesskit::TreeUpdate {
            self.ctx.enable_accesskit();
            self.step(vec![]);
            let Self {
                ctx,
                mode,
                show_history,
                show_settings,
                state,
            } = self;
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                top_bar_with_state(
                    ui,
                    mode,
                    show_history,
                    show_settings,
                    state,
                    MenuContext {
                        unit_category: UnitCategory::Volume,
                        language: Language::En,
                        theme: &Theme::light(),
                    },
                );
            });
            output.textures_delta.clear();
            output
                .platform_output
                .accesskit_update
                .take()
                .expect("accesskit tree update")
        }
    }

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
    fn header_exposes_named_navigation_title_groups_in_standard() {
        let mut harness = Harness::new();
        harness.state.show_mode_menu = true;
        let update = harness.tree();
        let labelled: Vec<(egui::Role, String)> = update
            .nodes
            .iter()
            .filter_map(|(_, node)| {
                node.label()
                    .or_else(|| node.value())
                    .map(|label| (node.role(), label.to_owned()))
            })
            .collect();
        for (role, label) in [
            (egui::Role::Button, "Menu"),
            (egui::Role::Heading, "Standard"),
            (egui::Role::Button, "History"),
            (egui::Role::Label, "Calculator"),
            (egui::Role::Label, "Converter"),
            (egui::Role::MenuItem, "Settings"),
        ] {
            assert!(
                labelled.iter().any(|(r, l)| *r == role && l == label),
                "missing {role:?} {label}"
            );
        }
        for mode in CALCULATOR_MODES {
            let item = navigation_title(mode, UnitCategory::Volume, Language::En);
            assert!(
                labelled
                    .iter()
                    .any(|(role, label)| *role == egui::Role::MenuItem && label == item),
                "missing menu item {item}"
            );
        }
        for category in UnitCategory::ALL {
            let item = unit_category_label(Language::En, category);
            assert!(
                labelled
                    .iter()
                    .any(|(role, label)| *role == egui::Role::MenuItem && label == item),
                "missing menu item {item}"
            );
        }
        assert_eq!(TOP_BAR_MODES.len(), 6);
        for (_, node) in update.nodes.iter() {
            if node.role() != egui::Role::MenuItem {
                continue;
            }
            let label = node.label().unwrap_or_default();
            assert_eq!(
                node.is_selected(),
                Some(label == "Standard"),
                "item {label}"
            );
        }
        for (label, selected) in [("Menu", true), ("History", false)] {
            let node = update
                .nodes
                .iter()
                .map(|(_, node)| node)
                .find(|node| node.role() == egui::Role::Button && node.label() == Some(label))
                .unwrap_or_else(|| panic!("missing button {label}"));
            let toggled = if selected {
                egui::accesskit::Toggled::True
            } else {
                egui::accesskit::Toggled::False
            };
            assert_eq!(node.toggled(), Some(toggled), "button {label} state");
        }
    }

    #[test]
    fn header_buttons_activate_from_keyboard() {
        let mut h = Harness::new();
        h.step(vec![]);
        for _ in 0..3 {
            h.step(vec![key_event(egui::Key::Tab)]);
        }
        let response = h.step(vec![key_event(egui::Key::Space)]);
        assert!(h.show_history);
        assert!(response.history_changed);
    }

    #[test]
    fn keyboard_menu_selection_changes_mode_and_closes_menu() {
        let mut h = Harness::new();
        h.step(vec![]);
        h.step(vec![key_event(egui::Key::Tab)]);
        h.step(vec![key_event(egui::Key::Space)]);
        assert!(h.state.show_mode_menu);
        for _ in 0..4 {
            h.step(vec![key_event(egui::Key::Tab)]);
        }
        let response = h.step(vec![key_event(egui::Key::Enter)]);
        assert_eq!(h.mode, Mode::Scientific);
        assert!(!h.state.show_mode_menu);
        assert!(response.mode_changed);
    }
}
