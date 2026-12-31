use eframe::egui;

use crate::calc::format::FormatOptions;
use crate::calc::{
    Action, Calculator, DateCalculator, Graphing, Programmer, Scientific, UnitConverter,
};
use crate::i18n::{Language, calc_error_label};
use crate::settings::Settings;

use super::theme::Theme;

mod date;
mod graphing;
mod input;
mod programmer;
mod scientific;
mod settings;
mod standard;
mod top_bar;
mod unit;
mod widgets;

pub use date::DateUi;
pub use graphing::GraphingUi;
pub use unit::UnitUi;

pub const WINDOW_SIZE: [f32; 2] = [360.0, 540.0];
pub const MIN_WINDOW_SIZE: [f32; 2] = [320.0, 500.0];
pub(super) const KEYPAD_MARGIN: i8 = 5;
pub const KEY_SPACING: f32 = 2.0;
const DISPLAY_FRACTION: f32 = 0.23;
const DISPLAY_MAX_FRACTION: f32 = 0.4;
const DISPLAY_MIN_HEIGHT: f32 = 80.0;
const DISPLAY_MAX_HEIGHT: f32 = 180.0;
pub(super) const DISPLAY_HORIZONTAL_PADDING: f32 = 10.0;
pub(super) const DISPLAY_VERTICAL_PADDING: f32 = 12.0;
pub(super) const DISPLAY_BOTTOM_PADDING: f32 = 20.0;
pub const BUTTON_CORNER_RADIUS: u8 = 4;
pub const DIGIT_FONT_SIZE: f32 = 24.0;
pub const OPERATOR_FONT_SIZE: f32 = 22.0;
pub const FUNCTION_FONT_SIZE: f32 = 18.0;
pub(super) const EXPRESSION_FONT_SIZE: f32 = 16.0;
pub(super) const DISPLAY_FONT_SIZE: f32 = 50.0;
pub(super) const TOP_BAR_HEIGHT: f32 = 48.0;
pub(super) const MEMORY_ROW_HEIGHT: f32 = 32.0;
pub(super) const MEMORY_FONT_SIZE: f32 = 14.0;
pub(super) const HISTORY_HEIGHT: f32 = 120.0;
pub(crate) const BACKSPACE_LABEL: &str = "⌫";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[rustfmt::skip]
pub enum Mode {
    #[default] Standard, Scientific, Programmer, Date, Unit, Graphing,
}

#[rustfmt::skip]
pub const CALCULATOR_MODES: [Mode; 5] = [
    Mode::Standard, Mode::Scientific, Mode::Graphing, Mode::Programmer, Mode::Date,
];
#[rustfmt::skip]
pub const TOP_BAR_MODES: [Mode; 6] = [
    Mode::Standard, Mode::Scientific, Mode::Graphing, Mode::Programmer,
    Mode::Date, Mode::Unit,
];

#[rustfmt::skip]
impl Mode {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "std" => Ok(Self::Standard), "sci" => Ok(Self::Scientific),
            "prog" => Ok(Self::Programmer), "date" => Ok(Self::Date),
            "unit" => Ok(Self::Unit), "graph" => Ok(Self::Graphing),
            other => Err(format!("invalid mode '{other}': expected std, sci, prog, date, unit or graph")),
        }
    }
    pub const fn label(self) -> &'static str {
        match self {
            Self::Standard => "Std", Self::Scientific => "Sci", Self::Programmer => "Prog",
            Self::Date => "Date", Self::Unit => "Unit", Self::Graphing => "Graph",
        }
    }
    pub fn short_label(self, language: Language) -> &'static str {
        let app_mode = match self {
            Self::Standard => crate::i18n::AppMode::Standard,
            Self::Scientific => crate::i18n::AppMode::Scientific,
            Self::Programmer => crate::i18n::AppMode::Programmer,
            Self::Date => crate::i18n::AppMode::Date,
            Self::Unit => crate::i18n::AppMode::Unit,
            Self::Graphing => crate::i18n::AppMode::Graphing,
        };
        app_mode.short_label(language)
    }
}

fn language_id() -> egui::Id {
    egui::Id::unique("calculator-active-language")
}

pub(in crate::ui::view) fn set_active_language(ctx: &egui::Context, language: Language) {
    ctx.data_mut(|data| data.insert_temp(language_id(), language));
}

pub(in crate::ui::view) fn active_language(ctx: &egui::Context) -> Language {
    ctx.data(|data| data.get_temp(language_id()).unwrap_or_default())
}

fn request_focus(ctx: &egui::Context, id: egui::Id) {
    ctx.memory_mut(|memory| memory.request_focus(id));
}

#[derive(Default)]
pub struct Models {
    pub standard: Calculator,
    pub scientific: Scientific,
    pub programmer: Programmer,
    pub date: DateCalculator,
    pub unit: UnitConverter,
    pub graphing: Graphing,
}

#[derive(Default)]
pub struct UiState {
    pub mode: Mode,
    pub show_history: bool,
    pub show_settings: bool,
    pub show_mode_menu: bool,
    pub date: DateUi,
    pub unit: UnitUi,
    pub graph: GraphingUi,
    pub format: FormatOptions,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Key,
    Function,
    Operator,
    Accent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButtonSpec {
    pub label: &'static str,
    pub action: Action,
    pub kind: ButtonKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButtonColors {
    pub background: egui::Color32,
    pub hover: egui::Color32,
    pub text: egui::Color32,
}

pub(crate) const fn button(label: &'static str, action: Action, kind: ButtonKind) -> ButtonSpec {
    ButtonSpec {
        label,
        action,
        kind,
    }
}

pub fn min_window_size(_mode: Mode) -> [f32; 2] {
    MIN_WINDOW_SIZE
}

pub fn button_colors(theme: &Theme, kind: ButtonKind) -> ButtonColors {
    match kind {
        ButtonKind::Key => ButtonColors {
            background: theme.key_background,
            hover: theme.key_hover,
            text: theme.key_text,
        },
        ButtonKind::Function | ButtonKind::Operator => ButtonColors {
            background: theme.function_key_background,
            hover: theme.function_key_hover,
            text: theme.function_key_text,
        },
        ButtonKind::Accent => ButtonColors {
            background: theme.accent,
            hover: theme.accent_hover,
            text: theme.accent_text,
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeypadFontScale {
    Small,
    Medium,
    Large,
}

impl KeypadFontScale {
    #[rustfmt::skip]
    pub fn for_button_height(height: f32) -> Self {
        if height < 44.0 { Self::Small } else if height < 88.0 { Self::Medium } else { Self::Large }
    }
    #[rustfmt::skip]
    pub fn digit_size(self) -> f32 {
        match self { Self::Small => 18.0, Self::Medium => DIGIT_FONT_SIZE, Self::Large => 38.0 }
    }
    #[rustfmt::skip]
    pub fn operator_size(self) -> f32 {
        match self { Self::Small => 18.0, Self::Medium => OPERATOR_FONT_SIZE, Self::Large => 32.0 }
    }
    #[rustfmt::skip]
    pub fn function_size(self) -> f32 {
        match self { Self::Small => 14.0, Self::Medium => FUNCTION_FONT_SIZE, Self::Large => 24.0 }
    }
}

pub fn button_font_size(kind: ButtonKind) -> f32 {
    button_font_size_at_scale(kind, KeypadFontScale::Medium)
}

pub fn button_font_size_for(kind: ButtonKind, button_size: egui::Vec2) -> f32 {
    button_font_size_at_scale(kind, KeypadFontScale::for_button_height(button_size.y))
}

fn button_font_size_at_scale(kind: ButtonKind, scale: KeypadFontScale) -> f32 {
    match kind {
        ButtonKind::Key | ButtonKind::Accent => scale.digit_size(),
        ButtonKind::Operator => scale.operator_size(),
        ButtonKind::Function => scale.function_size(),
    }
}

pub fn display_height(available_height: f32) -> f32 {
    let preferred =
        (available_height * DISPLAY_FRACTION).clamp(DISPLAY_MIN_HEIGHT, DISPLAY_MAX_HEIGHT);
    preferred
        .min(available_height * DISPLAY_MAX_FRACTION)
        .max(0.0)
}

pub fn keypad_button_size(available: egui::Vec2) -> egui::Vec2 {
    grid_button_size(available, standard::GRID_COLUMNS, standard::GRID_ROWS)
}

pub fn grid_button_size(available: egui::Vec2, columns: usize, rows: usize) -> egui::Vec2 {
    let column_spacing = KEY_SPACING * (columns as f32 - 1.0);
    let row_spacing = KEY_SPACING * (rows as f32 - 1.0);
    egui::vec2(
        ((available.x - column_spacing) / columns as f32).max(0.0),
        ((available.y - row_spacing) / rows as f32).max(0.0),
    )
}

#[rustfmt::skip]
fn mode_display_text(models: &Models, mode: Mode, language: Language) -> (String, String) {
    let (display, expression, error) = match mode {
        Mode::Standard => (models.standard.display(), models.standard.expression(), models.standard.error()),
        Mode::Scientific => (models.scientific.display(), models.scientific.expression(), models.scientific.error()),
        Mode::Programmer => (models.programmer.display(), models.programmer.expression(), models.programmer.error()),
        Mode::Date | Mode::Unit | Mode::Graphing => return (String::new(), String::new()),
    };
    match error {
        Some(error) => (calc_error_label(language, error).to_owned(), expression),
        None => (display, expression),
    }
}

fn reset_view_to_defaults(models: &mut Models, state: &mut UiState, settings: &Settings) {
    state.mode = Mode::Standard;
    state.show_mode_menu = false;
    models.unit = UnitConverter::new(settings.last_category);
    state.unit = UnitUi::default();
    state.unit.sync_category(&models.unit);
}

pub fn show(
    ui: &mut egui::Ui,
    models: &mut Models,
    state: &mut UiState,
    settings: &mut Settings,
    theme: &Theme,
) -> bool {
    let events = ui.ctx().input(|input| input.events.clone());
    let settings_was_open = state.show_settings;
    let copy_override = match state.mode {
        Mode::Date => Some(models.date.copy_text_localized(settings.language)),
        Mode::Unit => Some(state.unit.copy_text_with(&models.unit, state.format)),
        Mode::Graphing => Some(graphing::display_text(&state.graph)),
        Mode::Standard | Mode::Scientific | Mode::Programmer => None,
    };
    input::handle_keyboard_with_state(
        ui.ctx(),
        &events,
        &mut models.standard,
        &mut models.scientific,
        &mut models.programmer,
        &mut input::InputState {
            mode: &mut state.mode,
            show_settings: &mut state.show_settings,
            show_history: &mut state.show_history,
            unit: &mut state.unit,
            unit_converter: &mut models.unit,
            date: &mut state.date,
            copy_override,
        },
    );
    if !state.show_settings && settings_was_open {
        request_focus(ui.ctx(), top_bar::menu_button_id());
    }

    set_active_language(ui.ctx(), settings.language);
    let mut settings_changed = false;
    let margin = egui::Margin::same(KEYPAD_MARGIN);
    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(theme.background)
                .inner_margin(margin)
                .outer_margin(egui::Margin::ZERO)
                .corner_radius(egui::CornerRadius::same(theme.window_corner_radius)),
        )
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
            if !state.show_settings {
                let mut header_state = top_bar::TopBarState {
                    show_mode_menu: state.show_mode_menu,
                };
                let header = top_bar::top_bar_with_state(
                    ui,
                    &mut state.mode,
                    &mut state.show_history,
                    &mut state.show_settings,
                    &mut header_state,
                    widgets::MenuContext {
                        unit_category: models.unit.category(),
                        language: settings.language,
                        theme,
                    },
                );
                state.show_mode_menu = header_state.show_mode_menu;
                if header.mode_changed || header.history_changed {
                    state.show_mode_menu = false;
                }
                if header.settings_changed {
                    state.show_mode_menu = false;
                    state.show_settings = true;
                }
                if let Some(category) = header.unit_category_changed {
                    if header.mode_changed || models.unit.category() != category {
                        models.unit = UnitConverter::new(category);
                        state.unit = UnitUi::default();
                        state.unit.sync_category(&models.unit);
                    }
                    settings.last_category = category;
                    settings_changed = true;
                }
            }
            if state.show_settings {
                if !settings_was_open {
                    request_focus(ui.ctx(), settings::back_button_id());
                }
                let outcome = settings::show(ui, settings, &mut state.show_settings, theme);
                settings_changed = outcome.changed;
                if outcome.reset {
                    reset_view_to_defaults(models, state, settings);
                }
                if !state.show_settings {
                    request_focus(ui.ctx(), top_bar::menu_button_id());
                }
                return;
            }
            let has_display = matches!(
                state.mode,
                Mode::Standard | Mode::Scientific | Mode::Programmer
            );
            if has_display {
                let height = display_height(ui.available_height()).floor();
                let (display_text, expression_text) =
                    mode_display_text(models, state.mode, settings.language);
                let display_response = widgets::display(
                    ui,
                    &display_text,
                    expression_text.as_str(),
                    theme,
                    height,
                    false,
                );
                if let Some(action) = display_response.action {
                    match (state.mode, action) {
                        (Mode::Standard, standard::DisplayAction::CopyValue) => {
                            ui.ctx().copy_text(models.standard.copy_text());
                        }
                        (Mode::Scientific, standard::DisplayAction::CopyValue) => {
                            ui.ctx().copy_text(models.scientific.copy_text());
                        }
                        (Mode::Programmer, standard::DisplayAction::CopyValue) => {
                            ui.ctx().copy_text(models.programmer.copy_text());
                        }
                        (Mode::Standard, standard::DisplayAction::CopyExpression) => {
                            let expression = models.standard.expression();
                            if !expression.is_empty() {
                                ui.ctx().copy_text(expression);
                            }
                        }
                        (Mode::Scientific, standard::DisplayAction::CopyExpression) => {
                            let expression = models.scientific.expression();
                            if !expression.is_empty() {
                                ui.ctx().copy_text(expression);
                            }
                        }
                        (Mode::Programmer, standard::DisplayAction::CopyExpression) => {
                            let expression = models.programmer.expression();
                            if !expression.is_empty() {
                                ui.ctx().copy_text(expression);
                            }
                        }
                        (_, standard::DisplayAction::Paste) => {
                            ui.ctx()
                                .send_viewport_cmd(egui::ViewportCommand::RequestPaste);
                        }
                        (Mode::Standard, standard::DisplayAction::Clear) => {
                            models.standard.handle(Action::Clear);
                        }
                        (Mode::Scientific, standard::DisplayAction::Clear) => {
                            models.scientific.handle(Action::Clear);
                        }
                        (Mode::Programmer, standard::DisplayAction::Clear) => {
                            models
                                .programmer
                                .handle(crate::calc::ProgrammerAction::Clear);
                        }
                        _ => {}
                    }
                }
            }
            match state.mode {
                Mode::Standard => {
                    widgets::memory_row(ui, &mut models.standard, theme);
                    if state.show_history {
                        state.show_history =
                            widgets::history_panel(ui, &mut models.standard, theme);
                    }
                    widgets::keypad(
                        ui,
                        &standard::BUTTON_GRID,
                        standard::GRID_COLUMNS,
                        standard::GRID_ROWS,
                        theme,
                        &mut |action| models.standard.handle(action),
                    );
                }
                Mode::Scientific => scientific::show_with_history(
                    ui,
                    &mut models.scientific,
                    theme,
                    &mut state.show_history,
                ),
                Mode::Programmer => programmer::show(ui, &mut models.programmer, theme),
                Mode::Date => date::show_localized(
                    ui,
                    &mut models.date,
                    &mut state.date,
                    settings.language,
                    theme,
                ),
                Mode::Unit => {
                    let before = models.unit.category();
                    unit::show_with_format(
                        ui,
                        &mut models.unit,
                        &mut state.unit,
                        settings.language,
                        state.format,
                        theme,
                    );
                    if models.unit.category() != before {
                        settings.last_category = models.unit.category();
                        settings_changed = true;
                    }
                }
                Mode::Graphing => graphing::show(ui, &mut models.graphing, &mut state.graph, theme),
            }
        });
    settings_changed
}

#[cfg(test)]
mod tests;
