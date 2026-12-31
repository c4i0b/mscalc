use eframe::egui;

use crate::calc::date::{
    CalendarPicker, Date, DateCalculator, DateMode, DatePickerField, DateResult, Weekday,
    format_difference, format_long_date, format_short_date, format_total_days, month_name,
    weekday_short_name,
};
use crate::i18n::{Language, date_error_label, date_text};
use crate::ui::fonts;
use crate::ui::theme::Theme;
use crate::ui::view::BUTTON_CORNER_RADIUS;

use super::accessibility::paint_focus_ring;

const PANEL_PADDING: f32 = 6.0;
const HEADER_HEIGHT: f32 = 24.0;
const NAV_WIDTH: f32 = 26.0;
const WEEKDAY_HEIGHT: f32 = 14.0;
const DAY_HEIGHT: f32 = 22.0;
const TODAY_HEIGHT: f32 = 20.0;
const GRID_SPACING: f32 = 2.0;
const CARD_MARGIN: f32 = 16.0;

#[derive(Clone, Copy)]
enum NavAction {
    PrevYear,
    PrevMonth,
    NextMonth,
    NextYear,
}

pub(in crate::ui::view) fn calendar_label(language: Language) -> &'static str {
    date_text(language, "Calendar")
}

pub(in crate::ui::view) fn picker_toggle_button(
    ui: &mut egui::Ui,
    active: bool,
    accessible_label: &str,
    theme: &Theme,
    size: egui::Vec2,
) -> bool {
    calendar_button(ui, "", accessible_label, active, false, theme, size)
}

pub(in crate::ui::view) fn calendar_picker_panel(
    ui: &mut egui::Ui,
    picker: &mut CalendarPicker,
    selected: Date,
    theme: &Theme,
    language: Language,
    width: f32,
) -> Option<(DatePickerField, Date)> {
    let mut selection = None;
    let inner_width = (width - 2.0 * PANEL_PADDING).max(0.0);
    egui::Frame::new()
        .fill(theme.key_background)
        .stroke(egui::Stroke::new(1.0, theme.border))
        .corner_radius(egui::CornerRadius::same(BUTTON_CORNER_RADIUS))
        .inner_margin(egui::Margin::same(PANEL_PADDING as i8))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(GRID_SPACING, GRID_SPACING);
            ui.set_width(inner_width);
            header_row(ui, picker, theme, language, inner_width);
            let grid = picker.grid(Weekday::Sunday);
            let cell_width = ((inner_width - 6.0 * GRID_SPACING) / 7.0).max(1.0);
            weekday_row(ui, &grid, theme, language, cell_width);
            for row in grid.cells {
                ui.horizontal(|ui| {
                    for cell in row {
                        match cell.and_then(|day| grid.date(day).map(|date| (day, date))) {
                            Some((day, date)) => {
                                let day_text = day.to_string();
                                let accessible = format_short_date(date, language);
                                let is_selected = date == selected;
                                let is_today = date == picker.today();
                                if calendar_button(
                                    ui,
                                    &day_text,
                                    &accessible,
                                    is_selected,
                                    is_today,
                                    theme,
                                    egui::vec2(cell_width, DAY_HEIGHT),
                                ) {
                                    selection = picker.select_day(day);
                                }
                            }
                            None => {
                                ui.allocate_exact_size(
                                    egui::vec2(cell_width, DAY_HEIGHT),
                                    egui::Sense::hover(),
                                );
                            }
                        }
                    }
                });
            }
            let today_text = today_label(language);
            if calendar_button(
                ui,
                today_text,
                today_text,
                false,
                false,
                theme,
                egui::vec2(inner_width, TODAY_HEIGHT),
            ) {
                selection = picker.select_today();
            }
        });
    selection
}

fn today_label(language: Language) -> &'static str {
    date_text(language, "Today")
}

fn header_row(
    ui: &mut egui::Ui,
    picker: &mut CalendarPicker,
    theme: &Theme,
    language: Language,
    inner_width: f32,
) {
    let nav_size = egui::vec2(NAV_WIDTH, HEADER_HEIGHT);
    let label_width =
        (inner_width - 4.0 * (NAV_WIDTH + GRID_SPACING) - 4.0 * GRID_SPACING).max(40.0);
    ui.horizontal(|ui| {
        if nav_button(ui, "«", NavAction::PrevYear, theme, language, nav_size) {
            picker.prev_year();
        }
        if nav_button(ui, "‹", NavAction::PrevMonth, theme, language, nav_size) {
            picker.prev_month();
        }
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(label_width, HEADER_HEIGHT), egui::Sense::hover());
        let visible = picker.visible();
        let title = format!("{} {}", month_name(language, visible.month), visible.year);
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            &title,
            fonts::semibold(15.0),
            theme.display_text,
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), title.as_str())
        });
        if nav_button(ui, "›", NavAction::NextMonth, theme, language, nav_size) {
            picker.next_month();
        }
        if nav_button(ui, "»", NavAction::NextYear, theme, language, nav_size) {
            picker.next_year();
        }
    });
}

fn nav_button(
    ui: &mut egui::Ui,
    text: &str,
    action: NavAction,
    theme: &Theme,
    language: Language,
    size: egui::Vec2,
) -> bool {
    let label = match action {
        NavAction::PrevYear => "Previous year",
        NavAction::PrevMonth => "Previous month",
        NavAction::NextMonth => "Next month",
        NavAction::NextYear => "Next year",
    };
    let accessible = date_text(language, label);
    calendar_button(ui, text, accessible, false, false, theme, size)
}

fn weekday_row(
    ui: &mut egui::Ui,
    grid: &crate::calc::date::MonthGrid,
    theme: &Theme,
    language: Language,
    cell_width: f32,
) {
    ui.horizontal(|ui| {
        for weekday in grid.weekdays() {
            let (rect, response) = ui
                .allocate_exact_size(egui::vec2(cell_width, WEEKDAY_HEIGHT), egui::Sense::hover());
            let label = weekday_short_name(language, weekday);
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                label,
                fonts::semibold(11.0),
                theme.expression_text,
            );
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), label)
            });
        }
    });
}

fn calendar_button(
    ui: &mut egui::Ui,
    text: &str,
    accessible_label: &str,
    selected: bool,
    today: bool,
    theme: &Theme,
    size: egui::Vec2,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let (fill, hover, text_color) = if selected {
        (theme.accent, theme.accent_hover, theme.accent_text)
    } else {
        (theme.key_background, theme.key_hover, theme.key_text)
    };
    let background = if response.is_pointer_button_down_on() || response.hovered() {
        hover
    } else {
        fill
    };
    let border_color = if selected || today {
        theme.accent
    } else {
        theme.border
    };
    let border_width = if today && !selected { 2.0 } else { 1.0 };
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(BUTTON_CORNER_RADIUS),
        background,
        egui::Stroke::new(border_width, border_color),
        egui::StrokeKind::Inside,
    );
    if text.is_empty() {
        let center = rect.center();
        let stroke = egui::Stroke::new(1.5, text_color);
        for (dx, from_y, to_y) in [(-3.5, -1.5, 2.0), (3.5, -1.5, 2.0)] {
            painter.line_segment(
                [
                    egui::pos2(center.x + dx, center.y + from_y),
                    egui::pos2(center.x, center.y + to_y),
                ],
                stroke,
            );
        }
    } else {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            text,
            egui::FontId::proportional(if selected || today { 14.0 } else { 13.0 }),
            text_color,
        );
    }
    paint_focus_ring(painter, &response, rect, theme);
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::Button,
            ui.is_enabled(),
            selected,
            accessible_label,
        )
    });
    let response = if text.chars().all(|ch| ch.is_ascii_digit()) {
        response
    } else {
        response.on_hover_text(accessible_label)
    };
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

fn date_result_label(language: Language) -> &'static str {
    crate::i18n::text_label(language, "date_result")
}

pub(in crate::ui::view) fn result_summary(
    calculator: &DateCalculator,
    language: Language,
) -> (String, Option<String>, bool) {
    if let Some(error) = calculator.error() {
        return (date_error_label(language, error).to_string(), None, true);
    }
    match calculator.result() {
        Some(DateResult::Difference(difference)) => (
            format_difference(difference, language),
            (!difference.is_diff_in_days())
                .then(|| format_total_days(difference.total_days, language)),
            false,
        ),
        Some(DateResult::Date(date)) => (format_long_date(date, language), None, false),
        None => (String::new(), None, false),
    }
}

pub(in crate::ui::view) fn show_result_card(
    ui: &mut egui::Ui,
    calculator: &DateCalculator,
    language: Language,
    theme: &Theme,
    width: f32,
    height: f32,
) {
    let (primary, secondary, is_error) = result_summary(calculator, language);
    let caption = match calculator.mode() {
        DateMode::Difference => language.strings().difference,
        DateMode::AddSubtract => date_result_label(language),
    };
    let inner_width = (width - 2.0 * CARD_MARGIN).max(0.0);
    let inner_height = (height - 2.0 * CARD_MARGIN).max(0.0);
    let content_height = if secondary.is_some() { 82.0 } else { 52.0 };
    let top = ((inner_height - content_height) * 0.5).max(8.0);

    egui::Frame::new()
        .fill(theme.key_background)
        .stroke(egui::Stroke::new(1.0, theme.border))
        .corner_radius(egui::CornerRadius::same(BUTTON_CORNER_RADIUS))
        .inner_margin(egui::Margin::same(CARD_MARGIN as i8))
        .show(ui, |ui| {
            ui.set_width(inner_width);
            ui.set_min_height(inner_height);
            ui.add_space(top);
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(caption)
                        .size(12.0)
                        .color(theme.expression_text),
                );
                ui.add_space(2.0);
                let primary_color = if is_error {
                    ui.visuals().error_fg_color
                } else {
                    theme.display_text
                };
                let chars = primary.chars().count().max(1) as f32;
                let font_size = (inner_width / (chars * 0.56)).clamp(15.0, 26.0);
                let label = egui::RichText::new(primary.as_str())
                    .size(font_size)
                    .strong()
                    .color(primary_color);
                ui.label(label);
                if let Some(secondary) = secondary {
                    ui.add_space(4.0);
                    let total = egui::RichText::new(secondary.as_str()).size(14.0);
                    ui.label(total.color(theme.expression_text));
                }
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::date::{DateAction, DateCalculator, DateMode};
    use crate::ui::view::DateUi;

    #[test]
    fn date_ui_picker_navigates_selects_and_clears_fields() {
        let mut calc = DateCalculator::with_today(Date::new(2026, 12, 30).unwrap());
        let mut ui = DateUi::new(&calc);
        ui.toggle_picker(DatePickerField::From, &calc);
        assert!(ui.picker().is_open_for(DatePickerField::From));
        assert!(ui.navigate_picker_month(-1));
        assert_eq!(ui.picker().visible().month, 11);
        assert!(!ui.select_picker_day(&mut calc, 31));
        assert!(ui.select_picker_day(&mut calc, 15));
        assert_eq!(calc.from(), Date::new(2026, 11, 15).unwrap());
        assert!(!ui.picker().is_open());
        ui.toggle_picker(DatePickerField::To, &calc);
        assert!(ui.navigate_picker_year(1));
        assert_eq!(ui.picker().visible().year, 2027);
        assert!(ui.select_picker_day(&mut calc, 3));
        assert_eq!(calc.to(), Date::new(2027, 12, 3).unwrap());
        calc.handle(DateAction::SetMode(DateMode::AddSubtract));
        ui.sync_from(&calc);
        assert_eq!(calc.start(), Date::new(2026, 11, 15).unwrap());
        ui.toggle_picker(DatePickerField::Start, &calc);
        assert!(ui.select_picker_day(&mut calc, 4));
        assert_eq!(calc.start(), Date::new(2026, 11, 4).unwrap());
        ui.clear(&mut calc);
        assert_eq!(calc.from(), Date::new(2026, 12, 30).unwrap());
        assert!(!ui.picker().is_open());
    }

    #[test]
    fn result_summary_localizes_differences_and_errors() {
        let mut calc = DateCalculator::with_today(Date::new(2024, 1, 1).unwrap());
        calc.handle(crate::calc::DateAction::SetFrom(
            Date::new(2024, 1, 1).unwrap(),
        ));
        calc.handle(crate::calc::DateAction::SetTo(
            Date::new(2025, 3, 4).unwrap(),
        ));
        assert_eq!(
            result_summary(&calc, Language::En),
            (
                "1 year, 2 months, 3 days".to_string(),
                Some("428 days".to_string()),
                false
            )
        );
        let (primary, total, error) = result_summary(&calc, Language::PtBr);
        assert_eq!(primary, "1 ano, 2 meses, 3 dias");
        assert_eq!(total.as_deref(), Some("428 dias"));
        assert!(!error);

        calc.handle(DateAction::SetMode(DateMode::AddSubtract));
        calc.handle(DateAction::SetStart(date(2024, 1, 1)));
        calc.handle(DateAction::SetDays(1));
        assert_eq!(
            result_summary(&calc, Language::En),
            ("Tuesday, January 2, 2024".to_string(), None, false)
        );
        assert_eq!(
            result_summary(&calc, Language::PtBr).0,
            "terça-feira, 2 de janeiro de 2024"
        );
        calc.handle(DateAction::SetFromText("2023-02-29".to_string()));
        assert_eq!(result_summary(&calc, Language::PtBr).0, "Data inválida");
    }

    #[rustfmt::skip]
    fn date(year: i32, month: u8, day: u8) -> Date { Date::new(year, month, day).unwrap() }
    fn panel_frame(
        picker: &mut CalendarPicker,
        selected: Date,
        language: Language,
    ) -> (f32, Option<egui::accesskit::TreeUpdate>) {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let theme = Theme::light();
        let mut used_height = 0.0;
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(360.0, 540.0),
                )),
                ..egui::RawInput::default()
            },
            |ui| {
                let top = ui.cursor().min.y;
                calendar_picker_panel(ui, picker, selected, &theme, language, 350.0);
                used_height = ui.min_rect().bottom() - top;
            },
        );
        let update = output.platform_output.accesskit_update.take();
        output.textures_delta.clear();
        (used_height, update)
    }

    #[test]
    fn calendar_panel_stays_compact_at_phone_size() {
        let mut picker = CalendarPicker::new(date(2024, 2, 29));
        picker.open_for(DatePickerField::From, date(2024, 2, 29));
        let (used_height, _) = panel_frame(&mut picker, date(2024, 2, 29), Language::En);
        assert!(
            used_height > 100.0 && used_height <= 240.0,
            "panel height {used_height}"
        );
    }

    #[test]
    #[rustfmt::skip]
    fn calendar_panel_offers_a_today_shortcut_in_both_languages() {
        for (language, today, day_label) in [(Language::En, "Today", "03/10/2024"), (Language::PtBr, "Hoje", "10/03/2024")] {
            let mut picker = CalendarPicker::new(date(2024, 1, 15)); picker.open_for(DatePickerField::From, date(2024, 3, 10));
            let (_, update) = panel_frame(&mut picker, date(2024, 3, 10), language);
            let update = update.expect("accesskit tree");
            for expected in [today, day_label] {
                assert!(update.nodes.iter().any(|(_, node)| node.role() == egui::Role::Button && node.label() == Some(expected)), "missing {expected}");
            }
        }
    }

    #[test]
    #[rustfmt::skip]
    fn calendar_button_activates_from_keyboard() {
        let ctx = egui::Context::default(); let theme = Theme::light();
        let mut picker = CalendarPicker::new(date(2024, 1, 15)); picker.open_for(DatePickerField::From, date(2024, 3, 10));
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(360.0, 540.0));
        let mut frame = |events| { let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..egui::RawInput::default() }, |ui| { calendar_picker_panel(ui, &mut picker, date(2024, 3, 10), &theme, Language::En, 350.0); }); output.textures_delta.clear(); };
        let key = |key| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE };
        frame(Vec::new()); frame(Vec::new()); frame(vec![key(egui::Key::Tab)]); frame(vec![key(egui::Key::Enter)]);
        assert_eq!(picker.visible().year, 2023);
    }
}
