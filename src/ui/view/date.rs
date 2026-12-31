use eframe::egui;

use crate::calc::date::{
    CalendarPicker, Date, DateAction, DateCalculator, DateMode, DateOffset, DateOperation,
    DatePickerField as DateField, format_short_date,
};
use crate::i18n::{Language, date_text, text_label};

use super::super::theme::Theme;
use super::widgets::{
    apply_controls, calendar_label, calendar_picker_panel, caption, picker_toggle_button,
    selector_button, show_result_card, text_input,
};

const CONTROL_HEIGHT: f32 = 30.0;
const MODE_WIDTH: f32 = 190.0;
const OP_SIZE: egui::Vec2 = egui::vec2(96.0, CONTROL_HEIGHT);
const FIELD_HEIGHT: f32 = 36.0;
const OFFSET_HEIGHT: f32 = 32.0;
const OFFSET_SPACING: f32 = 8.0;
const MAX_OFFSET_WIDTH: f32 = 96.0;
const LABEL_HEIGHT: f32 = 16.0;
const CALENDAR_BUTTON_WIDTH: f32 = 34.0;
const CALENDAR_GAP: f32 = 4.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateUi {
    from: String,
    to: String,
    start: String,
    years: String,
    months: String,
    weeks: String,
    days: String,
    picker: CalendarPicker,
    language: Language,
}

impl DateUi {
    pub fn new(calculator: &DateCalculator) -> Self {
        let mut ui = Self {
            from: String::new(),
            to: String::new(),
            start: String::new(),
            years: "0".to_owned(),
            months: "0".to_owned(),
            weeks: "0".to_owned(),
            days: "0".to_owned(),
            picker: CalendarPicker::new(calculator.today()),
            language: Language::En,
        };
        ui.sync_from(calculator);
        ui
    }

    pub fn sync_from(&mut self, calculator: &DateCalculator) {
        let language = self.language;
        self.sync_from_localized(calculator, language);
    }

    fn sync_from_localized(&mut self, calculator: &DateCalculator, language: Language) {
        self.language = language;
        self.from = format_short_date(calculator.from(), language);
        self.to = format_short_date(calculator.to(), language);
        self.start = format_short_date(calculator.start(), language);
        self.years = calculator.offset().years.to_string();
        self.months = calculator.offset().months.to_string();
        self.weeks = calculator.offset().weeks.to_string();
        self.days = calculator.offset().days.to_string();
    }

    pub fn picker(&self) -> &CalendarPicker {
        &self.picker
    }

    pub fn toggle_picker(&mut self, field: DateField, calculator: &DateCalculator) {
        self.picker.toggle_for(field, field.date(calculator));
    }

    pub fn close_picker(&mut self) {
        self.picker.close();
    }

    pub fn navigate_picker_month(&mut self, delta: i32) -> bool {
        match delta {
            ..=-1 => self.picker.prev_month(),
            1.. => self.picker.next_month(),
            0 => false,
        }
    }

    pub fn navigate_picker_year(&mut self, delta: i32) -> bool {
        match delta {
            ..=-1 => self.picker.prev_year(),
            1.. => self.picker.next_year(),
            0 => false,
        }
    }

    pub fn select_picker_day(&mut self, calculator: &mut DateCalculator, day: u8) -> bool {
        let Some((field, date)) = self.picker.select_day(day) else {
            return false;
        };
        field.apply(calculator, date);
        self.sync_from(calculator);
        true
    }

    pub fn select_picker_today(&mut self, calculator: &mut DateCalculator) -> bool {
        let Some((field, date)) = self.picker.select_today() else {
            return false;
        };
        field.apply(calculator, date);
        self.sync_from(calculator);
        true
    }

    pub fn clear(&mut self, calculator: &mut DateCalculator) {
        calculator.handle(DateAction::Clear);
        self.sync_from(calculator);
        self.picker.close();
    }
}

impl Default for DateUi {
    fn default() -> Self {
        Self::new(&DateCalculator::new())
    }
}

impl DateField {
    fn label(self, language: Language) -> &'static str {
        let id = match self {
            Self::From | Self::Start => "date_field_from",
            Self::To => "date_field_to",
        };
        text_label(language, id)
    }

    fn date(self, calculator: &DateCalculator) -> Date {
        match self {
            Self::From => calculator.from(),
            Self::To => calculator.to(),
            Self::Start => calculator.start(),
        }
    }

    fn apply(self, calculator: &mut DateCalculator, date: Date) {
        calculator.handle(self.action(date));
    }

    fn apply_text(self, calculator: &mut DateCalculator, text: &str) {
        let action = match self {
            Self::From => DateAction::SetFromText(text.to_owned()),
            Self::To => DateAction::SetToText(text.to_owned()),
            Self::Start => DateAction::SetStartText(text.to_owned()),
        };
        calculator.handle(action);
    }
}

#[derive(Clone, Copy)]
enum OffsetField {
    Years,
    Months,
    Weeks,
    Days,
}

const OFFSET_FIELDS: [OffsetField; 4] = [
    OffsetField::Years,
    OffsetField::Months,
    OffsetField::Weeks,
    OffsetField::Days,
];

impl OffsetField {
    fn label(self, language: Language) -> &'static str {
        let strings = language.strings();
        match self {
            Self::Years => strings.years,
            Self::Months => strings.months,
            Self::Weeks => strings.weeks,
            Self::Days => strings.days,
        }
    }

    fn apply(self, calculator: &mut DateCalculator, value: i32) {
        let action = match self {
            Self::Years => DateAction::SetYears(value),
            Self::Months => DateAction::SetMonths(value),
            Self::Weeks => DateAction::SetWeeks(value),
            Self::Days => DateAction::SetDays(value),
        };
        calculator.handle(action);
    }
}

fn offset_field_width(available: f32) -> f32 {
    ((available - 3.0 * OFFSET_SPACING) / 4.0).clamp(0.0, MAX_OFFSET_WIDTH)
}

fn mode_label(mode: DateMode, language: Language) -> &'static str {
    let id = match mode {
        DateMode::Difference => "date_mode_difference",
        DateMode::AddSubtract => "date_mode_add_subtract",
    };
    text_label(language, id)
}

fn operation_label(operation: DateOperation, language: Language) -> &'static str {
    let strings = language.strings();
    match operation {
        DateOperation::Add => strings.add,
        DateOperation::Subtract => strings.subtract,
    }
}

pub(super) fn show_localized(
    ui: &mut egui::Ui,
    calculator: &mut DateCalculator,
    state: &mut DateUi,
    language: Language,
    theme: &Theme,
) {
    apply_controls(ui, theme);
    ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
    ui.spacing_mut().interact_size.y = CONTROL_HEIGHT;
    let width = ui.available_width();
    if state.language != language {
        state.sync_from_localized(calculator, language);
    }

    mode_selector(ui, calculator, state, language, theme);
    ui.add_space(8.0);

    match calculator.mode() {
        DateMode::Difference => {
            date_field_for(ui, DateField::From, calculator, state, language, theme);
            ui.add_space(6.0);
            date_field_for(ui, DateField::To, calculator, state, language, theme);
        }
        DateMode::AddSubtract => {
            ui.horizontal(|ui| {
                for operation in [DateOperation::Add, DateOperation::Subtract] {
                    let selected = calculator.operation() == operation;
                    if selector_button(
                        ui,
                        operation_label(operation, language),
                        selected,
                        theme,
                        OP_SIZE,
                    ) && !selected
                    {
                        calculator.handle(DateAction::SetOperation(operation));
                        state.sync_from(calculator);
                    }
                }
            });
            ui.add_space(6.0);
            date_field_for(ui, DateField::Start, calculator, state, language, theme);
            ui.add_space(6.0);
            let cell = offset_field_width(width);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = OFFSET_SPACING;
                for field in OFFSET_FIELDS {
                    let value = match field {
                        OffsetField::Years => &mut state.years,
                        OffsetField::Months => &mut state.months,
                        OffsetField::Weeks => &mut state.weeks,
                        OffsetField::Days => &mut state.days,
                    };
                    offset_field(ui, field, value, calculator, language, theme, cell);
                }
            });
        }
    }

    if let Some(field) = state.picker.open_field() {
        ui.add_space(6.0);
        let selected = field.date(calculator);
        let selection =
            calendar_picker_panel(ui, &mut state.picker, selected, theme, language, width);
        if let Some((field, date)) = selection {
            field.apply(calculator, date);
            state.sync_from(calculator);
        }
    }

    ui.add_space(10.0);
    let remaining = ui.available_height().max(0.0);
    show_result_card(ui, calculator, language, theme, width, remaining);
}

fn mode_selector(
    ui: &mut egui::Ui,
    calculator: &mut DateCalculator,
    state: &mut DateUi,
    language: Language,
    theme: &Theme,
) {
    let current = calculator.mode();
    let width = ui.available_width().min(MODE_WIDTH);
    let response = egui::ComboBox::from_id_salt("date-mode")
        .width(width)
        .selected_text(
            egui::RichText::new(mode_label(current, language))
                .size(14.0)
                .color(theme.key_text),
        )
        .show_ui(ui, |ui| {
            for mode in [DateMode::Difference, DateMode::AddSubtract] {
                if ui
                    .selectable_label(current == mode, mode_label(mode, language))
                    .clicked()
                    && current != mode
                {
                    calculator.handle(DateAction::SetMode(mode));
                    state.sync_from(calculator);
                }
            }
        });
    let label = date_text(language, "Mode");
    let _ = ui
        .ctx()
        .accesskit_node_builder(response.response.id, |node| node.set_label(label));
}

fn date_field_for(
    ui: &mut egui::Ui,
    field: DateField,
    calculator: &mut DateCalculator,
    state: &mut DateUi,
    language: Language,
    theme: &Theme,
) {
    let is_open = state.picker.is_open_for(field);
    let current = field.date(calculator);
    let value = match field {
        DateField::From => &mut state.from,
        DateField::To => &mut state.to,
        DateField::Start => &mut state.start,
    };
    if date_field(ui, field, value, calculator, language, theme, is_open) {
        state.picker.toggle_for(field, current);
    }
}

fn date_field(
    ui: &mut egui::Ui,
    field: DateField,
    value: &mut String,
    calculator: &mut DateCalculator,
    language: Language,
    theme: &Theme,
    picker_open: bool,
) -> bool {
    let width = ui.available_width();
    caption(
        ui,
        field.label(language),
        egui::vec2(width, LABEL_HEIGHT),
        theme,
    );
    let button_size = egui::vec2(CALENDAR_BUTTON_WIDTH, FIELD_HEIGHT);
    let input_width = (width - button_size.x - CALENDAR_GAP).max(80.0);
    let mut toggled = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = CALENDAR_GAP;
        let hint = text_label(language, "date_hint");
        let response = text_input(ui, value, input_width, FIELD_HEIGHT, hint, 16.0);
        annotate_input(ui, &response, field.label(language), value);
        if response.changed() {
            match Date::parse_localized(value, language) {
                Ok(date) => field.apply(calculator, date),
                Err(_) => field.apply_text(calculator, value),
            }
        }
        if response.lost_focus()
            && ui.input(|input| input.key_pressed(egui::Key::Enter))
            && Date::parse_localized(value, language).is_ok()
        {
            calculator.handle(DateAction::Calculate);
        }
        let accessible = format!("{} {}", calendar_label(language), field.label(language));
        if picker_toggle_button(ui, picker_open, &accessible, theme, button_size) {
            toggled = true;
        }
    });
    toggled
}

fn annotate_input(ui: &egui::Ui, response: &egui::Response, label: &str, text: &str) {
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::TextInput,
            ui.is_enabled(),
            format!("{label}: {text}"),
        )
    });
}

fn offset_field(
    ui: &mut egui::Ui,
    field: OffsetField,
    value: &mut String,
    calculator: &mut DateCalculator,
    language: Language,
    theme: &Theme,
    width: f32,
) {
    ui.vertical(|ui| {
        ui.set_width(width);
        caption(
            ui,
            field.label(language),
            egui::vec2(width, LABEL_HEIGHT),
            theme,
        );
        let response = text_input(ui, value, width, OFFSET_HEIGHT, "0", 15.0);
        annotate_input(ui, &response, field.label(language), value);
        if response.changed()
            && let Some(parsed) = DateOffset::parse_component_input(value)
        {
            let clamped = DateOffset::clamp_component(parsed);
            if value.trim().parse::<i32>() != Ok(clamped) {
                *value = clamped.to_string();
            }
            field.apply(calculator, clamped);
        }
        if response.lost_focus()
            && ui.input(|input| input.key_pressed(egui::Key::Enter))
            && DateOffset::parse_component_input(value).is_some()
        {
            calculator.handle(DateAction::Calculate);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[rustfmt::skip]
    fn day(year: i32, month: u8, day: u8) -> Date { Date::new(year, month, day).unwrap() }

    #[test]
    #[rustfmt::skip]
    fn show_localized_renders_inline_result_and_calendar_panel() {
        let ctx = egui::Context::default(); ctx.enable_accesskit();
        let theme = Theme::light();
        let mut calc = DateCalculator::with_today(day(2024, 1, 15));
        calc.handle(DateAction::SetFrom(day(2024, 1, 1)));
        calc.handle(DateAction::SetTo(day(2024, 3, 1)));
        let mut state = DateUi::new(&calc);
        state.toggle_picker(DateField::From, &calc);
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(360.0, 540.0));
        let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), ..egui::RawInput::default() }, |ui| {
            show_localized(ui, &mut calc, &mut state, Language::En, &theme);
        });
        let update = output.platform_output.accesskit_update.take().expect("tree");
        output.textures_delta.clear();
        let has_label = |expected: &str| update.nodes.iter().any(|(_, node)| node.label() == Some(expected) || node.value() == Some(expected));
        assert_eq!(state.from, "01/01/2024");
        assert!(has_label("January 2024"), "calendar month header missing");
        assert!(has_label("01/15/2024"), "localized day label missing");
        assert!(has_label("Calendar From"), "calendar toggle missing");
        assert!(has_label("Difference"), "result caption missing");
        assert!(has_label("2 months"), "inline difference result missing");
        assert!(has_label("60 days"), "inline total days line missing");
    }

    #[test]
    #[rustfmt::skip]
    fn localized_fields_switch_language_with_iso_fallback() {
        let calc = DateCalculator::with_today(day(2024, 2, 29)); let mut state = DateUi::new(&calc);
        assert_eq!(state.from, "02/29/2024"); state.sync_from_localized(&calc, Language::PtBr);
        assert_eq!((state.from.as_str(), state.to.as_str(), state.start.as_str()), ("29/02/2024", "29/02/2024", "29/02/2024"));
        assert_eq!(Date::parse_localized(&state.from, Language::PtBr), Ok(day(2024, 2, 29)));
        assert_eq!(Date::parse_localized("2024-02-29", Language::PtBr), Ok(day(2024, 2, 29)));
    }

    #[test]
    #[rustfmt::skip]
    fn localized_labels_follow_language() {
        let pt = Language::PtBr;
        assert_eq!((DateField::From.label(pt), DateField::To.label(pt), DateField::Start.label(pt), OffsetField::Weeks.label(pt), OffsetField::Months.label(pt)), ("De", "Até", "De", "Semanas", "Meses"));
        assert_eq!(mode_label(DateMode::Difference, pt), "Diferença entre datas");
        assert_eq!(mode_label(DateMode::AddSubtract, Language::En), "Add or subtract days");
    }
}
