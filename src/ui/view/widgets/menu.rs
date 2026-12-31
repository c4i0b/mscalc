use eframe::egui;

use crate::calc::UnitCategory;
use crate::i18n::{AppMode, Language, unit_category_label};
use crate::ui::fonts;
use crate::ui::theme::Theme;
use crate::ui::view::{BUTTON_CORNER_RADIUS, CALCULATOR_MODES, Mode};

use super::accessibility::paint_focus_ring;
use super::menu_icons::{paint_category_icon, paint_mode_icon};
use super::scroll::scroll_session_id;

const HEADER_TITLE_FONT: f32 = 18.0;
const MODE_MENU_WIDTH: f32 = 256.0;
const MENU_GROUP_HEIGHT: f32 = 24.0;
const MENU_ITEM_HEIGHT: f32 = 34.0;
const MENU_ITEM_FONT: f32 = 14.0;
const MENU_GROUP_FONT: f32 = 11.0;
const MENU_ITEM_TEXT_INSET: f32 = 38.0;
const MENU_FOOTER_TEXT_INSET: f32 = 12.0;
const MENU_ICON_CENTER_INSET: f32 = 20.0;
const MENU_SEPARATOR_HEIGHT: f32 = 9.0;
const MENU_VERTICAL_PADDING: f32 = 4.0;

#[derive(Clone, Copy)]
pub(in crate::ui::view) struct MenuContext<'a> {
    pub unit_category: UnitCategory,
    pub language: Language,
    pub theme: &'a Theme,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(in crate::ui::view) struct TopBarState {
    pub show_mode_menu: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(in crate::ui::view) struct TopBarResponse {
    pub mode_changed: bool,
    pub unit_category_changed: Option<UnitCategory>,
    pub history_changed: bool,
    pub settings_changed: bool,
}

pub(in crate::ui::view) fn mode_title(mode: Mode, language: Language) -> &'static str {
    let app_mode = match mode {
        Mode::Standard => AppMode::Standard,
        Mode::Scientific => AppMode::Scientific,
        Mode::Programmer => AppMode::Programmer,
        Mode::Date => AppMode::Date,
        Mode::Unit => AppMode::Unit,
        Mode::Graphing => AppMode::Graphing,
    };
    app_mode.label(language)
}

pub(in crate::ui::view) fn navigation_title(
    mode: Mode,
    unit_category: UnitCategory,
    language: Language,
) -> &'static str {
    if mode == Mode::Unit {
        unit_category_label(language, unit_category)
    } else {
        mode_title(mode, language)
    }
}

#[derive(Clone, Copy)]
enum MenuIcon {
    Mode(Mode),
    Category(UnitCategory),
}

pub(in crate::ui::view) fn title_font() -> egui::FontId {
    fonts::semibold(HEADER_TITLE_FONT)
}

fn menu_item_font(selected: bool) -> egui::FontId {
    if selected {
        fonts::semibold(MENU_ITEM_FONT)
    } else {
        egui::FontId::proportional(MENU_ITEM_FONT)
    }
}

fn menu_group_font() -> egui::FontId {
    fonts::semibold(MENU_GROUP_FONT)
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(in crate::ui::view) struct ModeMenuResult {
    pub selected_mode: Option<Mode>,
    pub selected_category: Option<UnitCategory>,
    pub settings_clicked: bool,
    pub close_requested: bool,
}

pub(in crate::ui::view) fn mode_menu(
    ui: &mut egui::Ui,
    top_bar_rect: egui::Rect,
    menu_button_hit: egui::Rect,
    mode: Mode,
    show_settings: bool,
    context: MenuContext<'_>,
) -> ModeMenuResult {
    let MenuContext {
        unit_category,
        language,
        theme,
    } = context;
    let origin = egui::pos2(top_bar_rect.left() + 4.0, top_bar_rect.bottom() + 2.0);
    let mut result = ModeMenuResult::default();
    let strings = language.strings();
    let screen = ui.ctx().content_rect();
    let max_height = (screen.bottom() - origin.y - 8.0).max(120.0);
    let scroll_id = scroll_session_id(ui.ctx(), "mode-menu-scroll");
    let area = egui::Area::new(egui::Id::unique("mode-menu"))
        .order(egui::Order::Foreground)
        .fixed_pos(origin)
        .show(ui.ctx(), |ui| {
            egui::Frame::new()
                .fill(theme.background)
                .corner_radius(egui::CornerRadius::same(BUTTON_CORNER_RADIUS))
                .inner_margin(egui::Margin::symmetric(0, MENU_VERTICAL_PADDING as i8))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt(scroll_id)
                        .max_height(max_height)
                        .auto_shrink([true, true])
                        .show(ui, |ui| {
                            ui.set_width(MODE_MENU_WIDTH);
                            ui.spacing_mut().item_spacing = egui::vec2(0.0, 1.0);
                            mode_menu_header(ui, strings.group_calculator, theme);
                            for option in CALCULATOR_MODES {
                                if mode_menu_item(
                                    ui,
                                    mode_title(option, language),
                                    mode == option,
                                    Some(MenuIcon::Mode(option)),
                                    theme,
                                ) {
                                    result.selected_mode = Some(option);
                                }
                            }
                            mode_menu_header(ui, strings.group_converter, theme);
                            for category in UnitCategory::ALL {
                                let selected = mode == Mode::Unit && unit_category == category;
                                if mode_menu_item(
                                    ui,
                                    unit_category_label(language, category),
                                    selected,
                                    Some(MenuIcon::Category(category)),
                                    theme,
                                ) {
                                    result.selected_category = Some(category);
                                }
                            }
                            menu_separator(ui, theme);
                            if mode_menu_item(
                                ui,
                                strings.settings_title,
                                show_settings,
                                None,
                                theme,
                            ) {
                                result.settings_clicked = true;
                            }
                        });
                    let mut border = ui.min_rect();
                    border.min.y -= MENU_VERTICAL_PADDING;
                    border.max.y += MENU_VERTICAL_PADDING;
                    ui.painter().rect_stroke(
                        border,
                        egui::CornerRadius::same(BUTTON_CORNER_RADIUS),
                        egui::Stroke::new(1.0, theme.border),
                        egui::StrokeKind::Inside,
                    );
                });
        });
    let menu_rect = area.response.rect;
    let pointer = ui.input(|i| i.pointer.interact_pos());
    let clicked_outside = ui.input(|i| i.pointer.any_click())
        && pointer.is_some_and(|pos| !menu_rect.contains(pos) && !menu_button_hit.contains(pos));
    result.close_requested = clicked_outside || ui.input(|i| i.key_pressed(egui::Key::Escape));
    result
}

fn mode_menu_header(ui: &mut egui::Ui, label: &str, theme: &Theme) {
    let width = ui.available_width();
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(width, MENU_GROUP_HEIGHT), egui::Sense::hover());
    ui.painter().text(
        egui::pos2(rect.left() + MENU_FOOTER_TEXT_INSET, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        menu_group_font(),
        theme.expression_text,
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), label));
}

fn menu_separator(ui: &mut egui::Ui, theme: &Theme) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(width, MENU_SEPARATOR_HEIGHT),
        egui::Sense::hover(),
    );
    ui.painter().line_segment(
        [
            egui::pos2(rect.left() + 8.0, rect.center().y),
            egui::pos2(rect.right() - 8.0, rect.center().y),
        ],
        egui::Stroke::new(1.0, theme.border),
    );
}

fn mode_menu_item(
    ui: &mut egui::Ui,
    label: &str,
    selected: bool,
    icon: Option<MenuIcon>,
    theme: &Theme,
) -> bool {
    let width = ui.available_width();
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(width, MENU_ITEM_HEIGHT), egui::Sense::click());
    let painter = ui.painter().clone();
    if selected {
        painter.rect_filled(
            rect,
            egui::CornerRadius::same(BUTTON_CORNER_RADIUS),
            theme.function_key_hover,
        );
        painter.rect_filled(
            egui::Rect::from_min_size(rect.min, egui::vec2(3.0, rect.height())),
            egui::CornerRadius::same(1),
            theme.accent,
        );
    } else if response.hovered() {
        painter.rect_filled(
            rect,
            egui::CornerRadius::same(BUTTON_CORNER_RADIUS),
            theme.function_key_background,
        );
    }
    let color = if selected {
        theme.accent
    } else {
        theme.key_text
    };
    if let Some(icon) = icon {
        let center = egui::pos2(rect.left() + MENU_ICON_CENTER_INSET, rect.center().y);
        match icon {
            MenuIcon::Mode(mode) => paint_mode_icon(&painter, center, mode, color),
            MenuIcon::Category(category) => paint_category_icon(&painter, center, category, color),
        }
    }
    let text_inset = if icon.is_some() {
        MENU_ITEM_TEXT_INSET
    } else {
        MENU_FOOTER_TEXT_INSET
    };
    let galley = painter.layout_no_wrap(label.to_owned(), menu_item_font(selected), theme.key_text);
    painter.galley(
        egui::pos2(
            rect.left() + text_inset,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        theme.key_text,
    );
    paint_focus_ring(&painter, &response, rect, theme);
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::MenuItem, ui.is_enabled(), label));
    let _ = ui
        .ctx()
        .accesskit_node_builder(response.id, |node| node.set_selected(selected));
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::view::TOP_BAR_MODES;

    #[test]
    fn mode_titles_are_full_names() {
        for language in [Language::En, Language::PtBr] {
            assert!(!mode_title(Mode::Standard, language).is_empty());
            assert!(!mode_title(Mode::Date, language).is_empty());
            assert!(!mode_title(Mode::Unit, language).is_empty());
        }
        assert_eq!(mode_title(Mode::Standard, Language::En), "Standard");
        assert_eq!(mode_title(Mode::Date, Language::En), "Date calculation");
        assert_eq!(mode_title(Mode::Unit, Language::En), "Unit converter");
        assert_eq!(mode_title(Mode::Standard, Language::PtBr), "Padrão");
    }

    #[test]
    fn title_and_menu_items_use_regular_or_semibold_emphasis() {
        assert_eq!(title_font(), fonts::semibold(HEADER_TITLE_FONT));
        assert_eq!(menu_item_font(true), fonts::semibold(MENU_ITEM_FONT));
        assert_eq!(
            menu_item_font(false),
            egui::FontId::proportional(MENU_ITEM_FONT)
        );
        assert_eq!(menu_group_font(), fonts::semibold(MENU_GROUP_FONT));
    }

    #[test]
    fn mode_menu_groups_match_official_order() {
        assert_eq!(
            CALCULATOR_MODES,
            [
                Mode::Standard,
                Mode::Scientific,
                Mode::Graphing,
                Mode::Programmer,
                Mode::Date,
            ]
        );
        assert_eq!(
            UnitCategory::ALL,
            [
                UnitCategory::Volume,
                UnitCategory::Length,
                UnitCategory::Mass,
                UnitCategory::Temperature,
                UnitCategory::Energy,
                UnitCategory::Area,
                UnitCategory::Speed,
                UnitCategory::Time,
                UnitCategory::Power,
                UnitCategory::Data,
                UnitCategory::Pressure,
                UnitCategory::Angle,
            ]
        );
        assert_eq!(
            navigation_title(Mode::Unit, UnitCategory::Volume, Language::En),
            "Volume"
        );
        assert_eq!(
            navigation_title(Mode::Standard, UnitCategory::Volume, Language::En),
            "Standard"
        );
        assert_eq!(TOP_BAR_MODES.len(), 6);
    }
    #[test]
    fn menu_width_matches_original_pane_and_items_fill_it() {
        const { assert!(MODE_MENU_WIDTH == 256.0) };
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let theme = Theme::light();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(360.0, 540.0));
        let run = |ctx: &egui::Context| {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..egui::RawInput::default()
                },
                |ui| {
                    let top_bar_rect =
                        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(360.0, 48.0));
                    let hit = egui::Rect::from_center_size(
                        egui::pos2(22.0, 24.0),
                        egui::vec2(32.0, 32.0),
                    );
                    let _ = mode_menu(
                        ui,
                        top_bar_rect,
                        hit,
                        Mode::Standard,
                        false,
                        MenuContext {
                            unit_category: UnitCategory::Volume,
                            language: Language::En,
                            theme: &theme,
                        },
                    );
                },
            )
        };
        let mut first = run(&ctx);
        first.textures_delta.clear();
        let mut output = run(&ctx);
        let tree = output
            .platform_output
            .accesskit_update
            .take()
            .expect("menu tree");
        output.textures_delta.clear();
        let mut count = 0;
        for (_, node) in tree.nodes.iter() {
            if node.role() != egui::Role::MenuItem || node.label() == Some("Settings") {
                continue;
            }
            let bounds = node.bounds().expect("menu item bounds");
            assert!(
                (bounds.x1 - bounds.x0 - f64::from(MODE_MENU_WIDTH)).abs() < 0.01,
                "item {:?} width {} != {}",
                node.label(),
                bounds.x1 - bounds.x0,
                MODE_MENU_WIDTH
            );
            count += 1;
        }
        assert!(count >= CALCULATOR_MODES.len() + UnitCategory::ALL.len());
        for clipped in &output.shapes {
            match &clipped.shape {
                egui::Shape::Rect(rect) if rect.rect.width() > MODE_MENU_WIDTH => {
                    panic!("menu shape wider than items: {:?}", rect.rect);
                }
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        if let egui::Shape::Rect(rect) = shape
                            && rect.rect.width() > MODE_MENU_WIDTH
                        {
                            panic!("menu shape wider than items: {:?}", rect.rect);
                        }
                    }
                }
                _ => {}
            }
        }
    }
}
