use eframe::egui;
use rust_decimal::Decimal;

use crate::calc::format::FormatOptions;
use crate::calc::unit::{
    UnitInput, UnitInputError, UnitSide, about_equal_to_with, format_display_value_with,
    localize_input_text,
};
use crate::calc::{Unit, UnitCategory, UnitConverter};
use crate::i18n::{
    Language, format_options, unit_category_label, unit_input_error_label, unit_label,
};
use crate::ui::fonts;

use super::super::theme::Theme;
use super::widgets::{apply_controls, paint_focus_ring, swap_button, unit_keypad};

#[cfg(test)]
pub use crate::calc::unit::MAX_INPUT_DIGITS;

const CONTROL_HEIGHT: f32 = 30.0;
const VALUE_HEIGHT: f32 = 44.0;
const SWAP_SIZE: egui::Vec2 = egui::vec2(88.0, CONTROL_HEIGHT);
const SECTION_GAP: f32 = 6.0;
const SUPPLEMENT_HEIGHT: f32 = 18.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitUi {
    pub input: String,
    supports_negative: bool,
}

impl Default for UnitUi {
    fn default() -> Self {
        Self {
            input: "1".to_string(),
            supports_negative: false,
        }
    }
}

impl UnitUi {
    fn entry(&self) -> UnitInput {
        UnitInput::from_encoded(&self.input)
    }

    fn set_entry(&mut self, entry: UnitInput) {
        self.input = entry.to_encoded();
    }

    pub fn sync_category(&mut self, converter: &UnitConverter) {
        self.supports_negative = converter.category().supports_negative();
        let mut entry = self.entry();
        entry.sanitize_for(converter.category());
        self.set_entry(entry);
    }

    pub fn supports_negative(&self) -> bool {
        self.supports_negative
    }

    pub fn activate(&mut self, side: UnitSide, converter: &UnitConverter) {
        let mut entry = self.entry();
        if entry.activate(side, converter).is_ok() {
            self.set_entry(entry);
        }
    }

    pub fn set_from_text(
        &mut self,
        converter: &UnitConverter,
        text: impl Into<String>,
    ) -> Result<Decimal, UnitInputError> {
        let mut entry = self.entry();
        let result = entry.set_from_text(converter, text);
        self.set_entry(entry);
        result
    }

    pub fn set_to_text(
        &mut self,
        converter: &UnitConverter,
        text: impl Into<String>,
    ) -> Result<Decimal, UnitInputError> {
        let mut entry = self.entry();
        let result = entry.set_to_text(converter, text);
        self.set_entry(entry);
        result
    }

    pub fn paste_text(
        &mut self,
        converter: &UnitConverter,
        raw: &str,
    ) -> Result<Decimal, UnitInputError> {
        let mut entry = self.entry();
        let result = entry.paste_text(converter, raw);
        self.set_entry(entry);
        result
    }

    pub fn copy_text(&self, converter: &UnitConverter) -> String {
        self.copy_text_with(converter, format_options(Language::En))
    }

    pub fn error_localized(&self, converter: &UnitConverter, language: Language) -> Option<String> {
        self.entry()
            .complement_decimal(converter)
            .err()
            .map(|error| unit_input_error_label(language, &error))
    }

    pub fn about_equal_suggestions(&self, converter: &UnitConverter) -> Vec<(Unit, String)> {
        self.about_equal_suggestions_with(converter, format_options(Language::En))
    }

    pub fn about_equal_suggestions_with(
        &self,
        converter: &UnitConverter,
        format: FormatOptions,
    ) -> Vec<(Unit, String)> {
        let entry = self.entry();
        let Ok(value) = entry.active_decimal() else {
            return Vec::new();
        };
        let source = match entry.active() {
            UnitSide::From => converter.from_unit(),
            UnitSide::To => converter.to_unit(),
        };
        about_equal_to_with(converter, source, value, format)
    }
}

#[rustfmt::skip]
impl UnitUi {
    pub fn active_side(&self) -> UnitSide { self.entry().active() }
    pub fn active_text(&self) -> String { self.entry().text().to_string() }
    pub fn press_digit(&mut self, digit: u8) { let mut entry = self.entry(); entry.press_digit(digit); self.set_entry(entry); }
    pub fn press_decimal(&mut self) { let mut entry = self.entry(); entry.press_decimal(); self.set_entry(entry); }
    pub fn backspace(&mut self) { let mut entry = self.entry(); entry.backspace(); self.set_entry(entry); }
    pub fn clear_entry(&mut self) { let mut entry = self.entry(); entry.clear_entry(); self.set_entry(entry); }
    pub fn toggle_sign(&mut self) { let mut entry = self.entry(); entry.toggle_sign_if(self.supports_negative); self.set_entry(entry); }
    pub fn swap(&mut self, converter: &mut UnitConverter) { let mut entry = self.entry(); entry.swap(converter); self.set_entry(entry); }
    pub fn copy_text_with(&self, _converter: &UnitConverter, format: FormatOptions) -> String { localize_input_text(self.entry().text(), format) }
    pub fn from_text_with(&self, converter: &UnitConverter, format: FormatOptions) -> String { field_text(&self.entry(), converter, UnitSide::From, format) }
    pub fn to_text_with(&self, converter: &UnitConverter, format: FormatOptions) -> String { field_text(&self.entry(), converter, UnitSide::To, format) }
}

fn field_text(
    entry: &UnitInput,
    converter: &UnitConverter,
    side: UnitSide,
    format: FormatOptions,
) -> String {
    if entry.active() == side {
        return localize_input_text(entry.text(), format);
    }
    match entry.complement_decimal(converter) {
        Ok(value) => format_display_value_with(value, format),
        Err(_) => "—".to_string(),
    }
}

#[allow(dead_code)]
pub(super) fn expression_text(converter: &UnitConverter) -> String {
    expression_text_localized(converter, Language::En)
}

pub(super) fn expression_text_localized(converter: &UnitConverter, language: Language) -> String {
    format!(
        "{} {} {}",
        unit_label(language, converter.from_unit()),
        language.strings().to_connector,
        unit_label(language, converter.to_unit())
    )
}

pub(super) fn show_with_format(
    ui: &mut egui::Ui,
    converter: &mut UnitConverter,
    state: &mut UnitUi,
    language: Language,
    format: FormatOptions,
    theme: &Theme,
) {
    let strings = language.strings();
    apply_controls(ui, theme);
    ui.spacing_mut().item_spacing = egui::vec2(4.0, SECTION_GAP);
    ui.spacing_mut().interact_size.y = CONTROL_HEIGHT;
    ui.spacing_mut().button_padding = egui::vec2(8.0, 4.0);
    let width = ui.available_width();
    state.sync_category(converter);
    if let Some(paste) = pending_paste(ui) {
        let _ = state.paste_text(converter, &paste);
    }

    category_row(ui, converter, state, language, theme);
    state.sync_category(converter);
    ui.add_space(SECTION_GAP);

    value_row(
        ui,
        strings.from,
        state.active_side() == UnitSide::From,
        theme,
        |ui| {
            let text = state.from_text_with(converter, format);
            let accessible = format!("{}: {text}", strings.from);
            if value_box(
                ui,
                &text,
                state.active_side() == UnitSide::From,
                ui.available_width(),
                &accessible,
                theme,
            ) && state.active_side() != UnitSide::From
            {
                state.activate(UnitSide::From, converter);
            }
        },
    );
    unit_selector(
        ui,
        "unit-from",
        converter,
        width,
        language,
        theme,
        |converter, unit| {
            let _ = converter.set_from_unit(unit);
        },
    );
    ui.add_space(SECTION_GAP);

    value_row(
        ui,
        strings.to,
        state.active_side() == UnitSide::To,
        theme,
        |ui| {
            let text = state.to_text_with(converter, format);
            let accessible = format!("{}: {text}", strings.to);
            if value_box(
                ui,
                &text,
                state.active_side() == UnitSide::To,
                ui.available_width(),
                &accessible,
                theme,
            ) && state.active_side() != UnitSide::To
            {
                state.activate(UnitSide::To, converter);
            }
        },
    );
    unit_selector(
        ui,
        "unit-to",
        converter,
        width,
        language,
        theme,
        |converter, unit| {
            let _ = converter.set_to_unit(unit);
        },
    );

    let error = state.error_localized(converter, language);
    let (supplement, is_error) = match error {
        Some(message) => (message, true),
        None => {
            let line = about_equal_line(state, converter, language, format)
                .unwrap_or_else(|| expression_text_localized(converter, language));
            (line, false)
        }
    };
    supplementary_line(ui, &supplement, is_error, width, theme);
    ui.add_space(SECTION_GAP);
    unit_keypad(ui, state, theme, format);
}

fn pending_paste(ui: &egui::Ui) -> Option<String> {
    ui.ctx().input(|input| {
        input.events.iter().find_map(|event| match event {
            egui::Event::Paste(text) => Some(text.clone()),
            _ => None,
        })
    })
}

fn about_equal_label(language: Language) -> &'static str {
    crate::i18n::text_label(language, "date_about_equal")
}

fn about_equal_line(
    state: &UnitUi,
    converter: &UnitConverter,
    language: Language,
    format: FormatOptions,
) -> Option<String> {
    let suggestions = state.about_equal_suggestions_with(converter, format);
    if suggestions.is_empty() {
        return None;
    }
    let values = suggestions
        .into_iter()
        .map(|(unit, value)| format!("{value} {}", unit.symbol()))
        .collect::<Vec<_>>()
        .join(", ");
    Some(format!("{} {values}", about_equal_label(language)))
}

fn value_row(
    ui: &mut egui::Ui,
    caption: &str,
    active: bool,
    theme: &Theme,
    content: impl FnOnce(&mut egui::Ui),
) {
    ui.horizontal(|ui| {
        let color = if active {
            theme.accent
        } else {
            theme.expression_text
        };
        ui.label(egui::RichText::new(caption).size(12.0).color(color));
        content(ui);
    });
}

fn value_box(
    ui: &mut egui::Ui,
    text: &str,
    active: bool,
    width: f32,
    accessible: &str,
    theme: &Theme,
) -> bool {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(width, VALUE_HEIGHT), egui::Sense::click());
    let border_color = if active { theme.accent } else { theme.border };
    let border_width = if active { 2.0 } else { 1.0 };
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(super::BUTTON_CORNER_RADIUS),
        theme.key_background,
        egui::Stroke::new(border_width, border_color),
        egui::StrokeKind::Inside,
    );
    painter.text(
        egui::pos2(rect.right() - 8.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        text,
        egui::FontId::proportional(24.0),
        theme.key_text,
    );
    paint_focus_ring(painter, &response, rect, theme);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::TextInput, ui.is_enabled(), accessible)
    });
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
    }
    response.clicked()
}

fn category_row(
    ui: &mut egui::Ui,
    converter: &mut UnitConverter,
    state: &mut UnitUi,
    language: Language,
    theme: &Theme,
) {
    let strings = language.strings();
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(strings.category)
                .size(12.0)
                .color(theme.expression_text),
        );
        let gap = ui.spacing().item_spacing.x;
        let combo_width = (ui.available_width() - SWAP_SIZE.x - 2.0 * gap).max(100.0);
        let response = egui::ComboBox::from_id_salt("unit-category")
            .width(combo_width)
            .selected_text(
                egui::RichText::new(unit_category_label(language, converter.category()))
                    .size(13.0)
                    .color(theme.key_text),
            )
            .show_ui(ui, |ui| {
                for category in UnitCategory::ALL {
                    if ui
                        .selectable_label(
                            converter.category() == category,
                            unit_category_label(language, category),
                        )
                        .clicked()
                    {
                        converter.set_category(category);
                        state.sync_category(converter);
                    }
                }
            });
        let _ = ui
            .ctx()
            .accesskit_node_builder(response.response.id, |node| {
                node.set_label(strings.category);
            });
        if swap_button(ui, theme, SWAP_SIZE, strings.swap, strings.swap_units) {
            state.swap(converter);
        }
    });
}

fn supplementary_line(ui: &mut egui::Ui, text: &str, is_error: bool, width: f32, theme: &Theme) {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(width, SUPPLEMENT_HEIGHT), egui::Sense::hover());
    let color = if is_error {
        ui.visuals().error_fg_color
    } else {
        theme.expression_text
    };
    ui.painter().text(
        egui::pos2(rect.left(), rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        fonts::semibold(12.0),
        color,
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), text));
}

fn unit_selector(
    ui: &mut egui::Ui,
    id: &str,
    converter: &mut UnitConverter,
    width: f32,
    language: Language,
    theme: &Theme,
    apply: impl Fn(&mut UnitConverter, Unit),
) {
    let selected = if id == "unit-from" {
        converter.from_unit()
    } else {
        converter.to_unit()
    };
    let category = converter.category();
    let selected_text = unit_label(language, selected);
    let response = egui::ComboBox::from_id_salt(id)
        .width(width)
        .selected_text(
            egui::RichText::new(selected_text)
                .size(14.0)
                .color(theme.key_text),
        )
        .show_ui(ui, |ui| {
            for &unit in category.units() {
                if ui
                    .selectable_label(unit == selected, unit_label(language, unit))
                    .clicked()
                {
                    apply(converter, unit);
                }
            }
        });
    let label = if id == "unit-from" {
        language.strings().from
    } else {
        language.strings().to
    };
    let _ = ui
        .ctx()
        .accesskit_node_builder(response.response.id, |node| node.set_label(label));
}
