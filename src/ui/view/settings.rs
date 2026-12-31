use eframe::egui;

use crate::calc::AngleUnit;
use crate::calc::format::NumberFormat;
use crate::i18n::{Language, Strings};
use crate::settings::{Settings, ThemeChoice};
use crate::ui::fonts;

use super::super::theme::Theme;
use super::widgets;

pub(super) const SETTINGS_HEADER_HEIGHT: f32 = 48.0;
pub(super) const SETTINGS_BODY_PADDING: i8 = 24;

pub(super) fn back_button_id() -> egui::Id {
    egui::Id::unique("calculator-settings-back-button")
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct SettingsOutcome {
    pub changed: bool,
    pub reset: bool,
}

/// Renders the full-page settings overlay.
pub(super) fn show(
    ui: &mut egui::Ui,
    settings: &mut Settings,
    show_settings: &mut bool,
    theme: &Theme,
) -> SettingsOutcome {
    let mut outcome = SettingsOutcome::default();
    let mut strings = settings.language.strings();
    widgets::apply_controls(ui, theme);
    ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
    settings_header(ui, strings, show_settings, theme);
    if !*show_settings {
        return outcome;
    }
    let scroll_id = widgets::scroll_session_id(ui.ctx(), "settings-scroll");
    egui::ScrollArea::vertical()
        .id_salt(scroll_id)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Frame::new()
                .inner_margin(egui::Margin::same(SETTINGS_BODY_PADDING))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing = egui::vec2(0.0, 5.0);
                    appearance_section(ui, settings, &mut strings, &mut outcome.changed, theme);
                    ui.add_space(8.0);
                    app_settings_section(ui, settings, &mut strings, &mut outcome, theme);
                    ui.add_space(8.0);
                    about_section(ui, strings, theme);
                    ui.add_space(4.0);
                });
        });
    outcome
}

fn settings_header(ui: &mut egui::Ui, strings: &Strings, show_settings: &mut bool, theme: &Theme) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(width, SETTINGS_HEADER_HEIGHT),
        egui::Sense::hover(),
    );
    let painter = ui.painter().clone();
    painter.line_segment(
        [
            egui::pos2(rect.left(), rect.bottom() - 0.5),
            egui::pos2(rect.right(), rect.bottom() - 0.5),
        ],
        egui::Stroke::new(1.0, theme.border),
    );
    let back_rect = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 12.0, rect.top() + 8.0),
        egui::vec2(76.0, 32.0),
    );
    let back = ui.interact(back_rect, back_button_id(), egui::Sense::click());
    if back.is_pointer_button_down_on() || back.hovered() {
        painter.rect_filled(
            back_rect,
            egui::CornerRadius::same(super::BUTTON_CORNER_RADIUS),
            if back.is_pointer_button_down_on() {
                theme.function_key_hover
            } else {
                theme.function_key_background
            },
        );
    }
    let galley = painter.layout_no_wrap(
        strings.back.to_owned(),
        egui::FontId::proportional(14.0),
        theme.key_text,
    );
    let arrow_width = 10.0;
    let gap = 5.0;
    let total = arrow_width + gap + galley.size().x;
    let start = back_rect.center().x - total / 2.0;
    let cy = back_rect.center().y;
    let stroke = egui::Stroke::new(1.5, theme.key_text);
    painter.line_segment(
        [egui::pos2(start + arrow_width, cy), egui::pos2(start, cy)],
        stroke,
    );
    painter.line_segment(
        [egui::pos2(start + 3.5, cy - 3.5), egui::pos2(start, cy)],
        stroke,
    );
    painter.line_segment(
        [egui::pos2(start + 3.5, cy + 3.5), egui::pos2(start, cy)],
        stroke,
    );
    painter.galley(
        egui::pos2(start + arrow_width + gap, cy - galley.size().y / 2.0),
        galley,
        theme.key_text,
    );
    widgets::paint_focus_ring(&painter, &back, back_rect, theme);
    back.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), strings.back)
    });
    if back.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if back.clicked() {
        *show_settings = false;
    }
    let title = strings.settings_title;
    let title_x = back_rect.right() + 12.0;
    let title_galley =
        painter.layout_no_wrap(title.to_owned(), fonts::semibold(18.0), theme.key_text);
    let title_size = title_galley.size();
    let title_rect = egui::Rect::from_min_size(
        egui::pos2(title_x - 2.0, rect.top() + 8.0),
        egui::vec2(title_size.x + 4.0, 32.0),
    );
    let title_response = ui.interact(
        title_rect,
        ui.scope_id().with("settings-title"),
        egui::Sense::focusable_noninteractive(),
    );
    painter.galley(
        egui::pos2(title_x, cy - title_size.y / 2.0),
        title_galley,
        theme.key_text,
    );
    widgets::paint_focus_ring(&painter, &title_response, title_rect, theme);
    title_response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Heading, ui.is_enabled(), title));
}

fn appearance_section(
    ui: &mut egui::Ui,
    settings: &mut Settings,
    strings: &mut &'static Strings,
    changed: &mut bool,
    theme: &Theme,
) {
    section_heading(ui, strings.appearance, theme);
    field_label(ui, strings.number_format, theme);
    for (choice, label) in [
        (NumberFormat::Period, "1,234.56"),
        (NumberFormat::Comma, "1.234,56"),
        (NumberFormat::System, strings.system),
    ] {
        if radio_row(ui, label, settings.number_format == choice, theme)
            && settings.number_format != choice
        {
            settings.number_format = choice;
            *changed = true;
        }
    }
    field_label(ui, strings.theme, theme);
    for (choice, label) in [
        (ThemeChoice::Light, strings.light),
        (ThemeChoice::Dark, strings.dark),
        (ThemeChoice::System, strings.system),
    ] {
        if radio_row(ui, label, settings.theme == choice, theme) && settings.theme != choice {
            settings.theme = choice;
            *changed = true;
        }
    }
}

fn app_settings_section(
    ui: &mut egui::Ui,
    settings: &mut Settings,
    strings: &mut &'static Strings,
    outcome: &mut SettingsOutcome,
    theme: &Theme,
) {
    let changed = &mut outcome.changed;
    section_heading(ui, strings.app_settings, theme);
    field_label(ui, strings.language, theme);
    for language in Language::ALL {
        if radio_row(ui, language.label(), settings.language == language, theme)
            && settings.language != language
        {
            settings.language = language;
            *strings = settings.language.strings();
            *changed = true;
        }
    }
    field_label(ui, strings.angle_unit, theme);
    for (unit, label) in [
        (AngleUnit::Radians, strings.radians),
        (AngleUnit::Degrees, strings.degrees),
        (AngleUnit::Gradians, strings.gradians),
    ] {
        if radio_row(ui, label, settings.angle_unit == unit, theme) && settings.angle_unit != unit {
            settings.angle_unit = unit;
            *changed = true;
        }
    }
    ui.add_space(4.0);
    if action_button(ui, strings.reset_defaults, theme) {
        reset_settings(settings, strings, outcome);
    }
    ui.label(
        egui::RichText::new(strings.saved_note)
            .size(12.0)
            .color(theme.expression_text),
    );
}

fn reset_settings(
    settings: &mut Settings,
    strings: &mut &'static Strings,
    outcome: &mut SettingsOutcome,
) {
    *settings = Settings::default();
    *strings = settings.language.strings();
    outcome.changed = true;
    outcome.reset = true;
}

fn about_section(ui: &mut egui::Ui, strings: &Strings, theme: &Theme) {
    section_heading(ui, strings.about, theme);
    ui.label(
        egui::RichText::new(format!("{} {}", crate::APP_NAME, env!("CARGO_PKG_VERSION")))
            .font(fonts::semibold(15.0))
            .color(theme.display_text),
    );
    ui.label(
        egui::RichText::new(strings.license)
            .size(13.0)
            .color(theme.key_text),
    );
    ui.add(
        egui::Label::new(
            egui::RichText::new(strings.not_affiliated)
                .size(13.0)
                .color(theme.expression_text),
        )
        .wrap(),
    );
}

fn section_heading(ui: &mut egui::Ui, text: &str, theme: &Theme) {
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(text)
            .font(fonts::semibold(16.0))
            .color(theme.display_text),
    );
}

fn field_label(ui: &mut egui::Ui, text: &str, theme: &Theme) {
    ui.label(
        egui::RichText::new(text)
            .size(12.0)
            .color(theme.expression_text),
    );
}

fn radio_row(ui: &mut egui::Ui, label: &str, selected: bool, theme: &Theme) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 28.0), egui::Sense::click());
    let painter = ui.painter().clone();
    if response.hovered() {
        painter.rect_filled(
            rect,
            egui::CornerRadius::same(super::BUTTON_CORNER_RADIUS),
            theme.function_key_background,
        );
    }
    let center = egui::pos2(rect.left() + 10.0, rect.center().y);
    let ring = if selected {
        theme.accent
    } else {
        theme.expression_text
    };
    painter.circle_stroke(center, 7.0, egui::Stroke::new(1.5, ring));
    if selected {
        painter.circle_filled(center, 3.5, theme.accent);
    }
    painter.text(
        egui::pos2(rect.left() + 26.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(14.0),
        theme.key_text,
    );
    widgets::paint_focus_ring(&painter, &response, rect, theme);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::RadioButton, ui.is_enabled(), selected, label)
    });
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

fn action_button(ui: &mut egui::Ui, label: &str, theme: &Theme) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 32.0), egui::Sense::click());
    let painter = ui.painter().clone();
    let fill = if response.is_pointer_button_down_on() || response.hovered() {
        theme.key_hover
    } else {
        theme.key_background
    };
    painter.rect(
        rect,
        egui::CornerRadius::same(super::BUTTON_CORNER_RADIUS),
        fill,
        egui::Stroke::new(1.0, theme.border),
        egui::StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(14.0),
        theme.key_text,
    );
    widgets::paint_focus_ring(&painter, &response, rect, theme);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::AppMode;

    #[test]
    fn settings_defaults_are_stable() {
        let settings = Settings::default();
        assert_eq!(settings.theme, ThemeChoice::System);
        assert_eq!(settings.number_format, NumberFormat::System);
        assert_eq!(settings.angle_unit, AngleUnit::Degrees);
        assert_eq!(settings.language, Language::En);
        assert_eq!(settings.last_mode, AppMode::Standard);
        assert_eq!(settings.last_category, crate::calc::UnitCategory::Volume);
    }

    #[test]
    fn reset_defaults_restores_settings_and_marks_reset() {
        let mut settings = Settings {
            number_format: NumberFormat::Comma,
            theme: ThemeChoice::Dark,
            angle_unit: AngleUnit::Radians,
            language: Language::PtBr,
            last_mode: AppMode::Scientific,
            last_category: crate::calc::UnitCategory::Length,
        };
        let mut strings = settings.language.strings();
        let mut outcome = SettingsOutcome::default();
        reset_settings(&mut settings, &mut strings, &mut outcome);
        assert_eq!(settings, Settings::default());
        assert_eq!(strings.language, "Language");
        assert!(outcome.changed && outcome.reset);
    }

    #[test]
    fn settings_page_has_full_header_scroll_body_radios_and_about() {
        assert_eq!(SETTINGS_HEADER_HEIGHT, 48.0);
        assert_eq!(SETTINGS_HEADER_HEIGHT, super::super::TOP_BAR_HEIGHT);
        assert_eq!(SETTINGS_BODY_PADDING, 24);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let theme = Theme::light();
        let mut settings = Settings::default();
        let mut open = true;
        let run = |ctx: &egui::Context, settings: &mut Settings, open: &mut bool| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(360.0, 540.0),
                )),
                ..egui::RawInput::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                show(ui, settings, open, &theme);
            });
            let tree = output.platform_output.accesskit_update.take();
            output.textures_delta.clear();
            tree
        };
        run(&ctx, &mut settings, &mut open);
        let update = run(&ctx, &mut settings, &mut open).expect("accesskit tree update");
        let labels: Vec<String> = update
            .nodes
            .iter()
            .filter_map(|(_, node)| node.label().or_else(|| node.value()).map(str::to_owned))
            .collect();
        for label in [
            "Settings",
            "Back",
            "Appearance",
            "Number format",
            "1,234.56",
            "1.234,56",
            "App theme",
            "Light",
            "Dark",
            "Use system setting",
            "App settings",
            "Language",
            "Angle unit",
            "Reset to defaults",
            "About",
            "MIT License",
            "Independent project, not affiliated with Microsoft.",
        ] {
            assert!(
                labels.iter().any(|actual| actual == label),
                "missing {label}"
            );
        }
        let version = format!("{} {}", crate::APP_NAME, env!("CARGO_PKG_VERSION"));
        assert!(labels.iter().any(|actual| actual == &version));
        let radio_labels: Vec<(&str, bool)> = update
            .nodes
            .iter()
            .filter(|(_, node)| node.role() == egui::Role::RadioButton)
            .filter_map(|(_, node)| {
                node.label().map(|label| {
                    (
                        label,
                        node.toggled() == Some(egui::accesskit::Toggled::True),
                    )
                })
            })
            .collect();
        for (label, selected) in [
            ("1,234.56", false),
            ("1.234,56", false),
            ("Light", false),
            ("Dark", false),
            ("Use system setting", true),
            ("English", true),
            ("Português", false),
            ("Degrees", true),
            ("Radians", false),
            ("Gradians", false),
        ] {
            assert!(
                radio_labels
                    .iter()
                    .any(|(actual, actual_selected)| *actual == label
                        && *actual_selected == selected),
                "radio {label} selected={selected} missing in {radio_labels:?}"
            );
        }
        let label_y = |expected: &str| {
            update.nodes.iter().find_map(|(_, node)| {
                (node.label().or_else(|| node.value()) == Some(expected))
                    .then(|| node.bounds().map(|bounds| bounds.y0))
                    .flatten()
            })
        };
        assert!(
            label_y("Number format") < label_y("App theme"),
            "number format must appear before app theme"
        );
        let angle_order: Vec<&str> = radio_labels
            .iter()
            .map(|(label, _)| *label)
            .filter(|label| matches!(*label, "Degrees" | "Radians" | "Gradians"))
            .rev()
            .collect();
        assert_eq!(angle_order, ["Radians", "Degrees", "Gradians"]);
        assert!(update.nodes.iter().any(|(_, node)| {
            node.role() == egui::Role::Button && node.label() == Some("Back")
        }));
    }
}
