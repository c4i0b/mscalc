use crate::i18n::{Language, date_error_label};

use super::calendar::{Date, DateDifference, DateError, DateOffset};
use super::format::{format_difference, format_long_date, format_offset, format_total_days};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateMode {
    Difference,
    AddSubtract,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateOperation {
    Add,
    Subtract,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DateAction {
    SetMode(DateMode),
    SetOperation(DateOperation),
    SetFrom(Date),
    SetTo(Date),
    SetStart(Date),
    SetFromText(String),
    SetToText(String),
    SetStartText(String),
    SetYears(i32),
    SetMonths(i32),
    SetWeeks(i32),
    SetDays(i32),
    Calculate,
    Clear,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateResult {
    Difference(DateDifference),
    Date(Date),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateCalculator {
    today: Date,
    mode: DateMode,
    operation: DateOperation,
    from: Date,
    to: Date,
    start: Date,
    offset: DateOffset,
    result: Option<DateResult>,
    error: Option<DateError>,
}

impl Default for DateCalculator {
    fn default() -> Self {
        Self::new()
    }
}

impl DateCalculator {
    pub fn new() -> Self {
        Self::with_today(Date::today())
    }

    pub fn with_today(today: Date) -> Self {
        let mut calculator = Self {
            today,
            mode: DateMode::Difference,
            operation: DateOperation::Add,
            from: today,
            to: today,
            start: today,
            offset: DateOffset::ZERO,
            result: None,
            error: None,
        };
        calculator.recalculate();
        calculator
    }

    pub fn new_with_today(today: Date) -> Self {
        Self::with_today(today)
    }

    pub fn handle(&mut self, action: DateAction) {
        match action {
            DateAction::SetMode(mode) => {
                if mode != self.mode {
                    match mode {
                        DateMode::AddSubtract => self.start = self.from,
                        DateMode::Difference => self.from = self.start,
                    }
                    self.mode = mode;
                }
            }
            DateAction::SetOperation(operation) => self.operation = operation,
            DateAction::SetFrom(date) => self.from = date,
            DateAction::SetTo(date) => self.to = date,
            DateAction::SetStart(date) => self.start = date,
            DateAction::SetFromText(text) => {
                if !self.set_text_field(DateField::From, &text) {
                    return;
                }
            }
            DateAction::SetToText(text) => {
                if !self.set_text_field(DateField::To, &text) {
                    return;
                }
            }
            DateAction::SetStartText(text) => {
                if !self.set_text_field(DateField::Start, &text) {
                    return;
                }
            }
            DateAction::SetYears(years) => {
                self.offset.years = DateOffset::clamp_component(years);
            }
            DateAction::SetMonths(months) => {
                self.offset.months = DateOffset::clamp_component(months);
            }
            DateAction::SetWeeks(weeks) => {
                self.offset.weeks = DateOffset::clamp_component(weeks);
            }
            DateAction::SetDays(days) => {
                self.offset.days = DateOffset::clamp_component(days);
            }
            DateAction::Calculate => self.recalculate(),
            DateAction::Clear => {
                let today = self.today;
                *self = Self::with_today(today);
                return;
            }
        }
        self.recalculate();
    }

    pub fn display(&self) -> String {
        self.display_localized(Language::En)
    }

    pub fn display_localized(&self, language: Language) -> String {
        if let Some(error) = self.error {
            return date_error_label(language, error).to_string();
        }
        match self.result {
            Some(DateResult::Difference(difference)) => format_difference(difference, language),
            Some(DateResult::Date(date)) => date.to_string(),
            None => String::new(),
        }
    }

    pub fn expression(&self) -> String {
        self.expression_localized(Language::En)
    }

    pub fn expression_localized(&self, language: Language) -> String {
        if self.error.is_some() {
            return String::new();
        }
        match self.result {
            Some(DateResult::Difference(difference)) => format!(
                "{} to {} ({} total)",
                self.from,
                self.to,
                format_total_days(difference.total_days, language)
            ),
            Some(DateResult::Date(date)) => {
                let symbol = match self.operation {
                    DateOperation::Add => "+",
                    DateOperation::Subtract => "-",
                };
                format!(
                    "{} {} {} = {}",
                    self.start,
                    symbol,
                    format_offset(self.offset, language),
                    date
                )
            }
            None => String::new(),
        }
    }

    pub fn copy_text(&self) -> String {
        self.copy_text_localized(Language::En)
    }

    pub fn copy_text_localized(&self, language: Language) -> String {
        if let Some(error) = self.error {
            return date_error_label(language, error).to_string();
        }
        match self.result {
            Some(DateResult::Difference(difference)) => format_difference(difference, language),
            Some(DateResult::Date(date)) => format_long_date(date, language),
            None => String::new(),
        }
    }

    pub fn error(&self) -> Option<DateError> {
        self.error
    }

    pub fn result(&self) -> Option<DateResult> {
        self.result
    }

    pub fn today(&self) -> Date {
        self.today
    }

    pub fn mode(&self) -> DateMode {
        self.mode
    }

    pub fn operation(&self) -> DateOperation {
        self.operation
    }

    pub fn from(&self) -> Date {
        self.from
    }

    pub fn to(&self) -> Date {
        self.to
    }

    pub fn start(&self) -> Date {
        self.start
    }

    pub fn offset(&self) -> DateOffset {
        self.offset
    }

    fn set_text_field(&mut self, field: DateField, text: &str) -> bool {
        match Date::parse(text) {
            Ok(date) => {
                match field {
                    DateField::From => self.from = date,
                    DateField::To => self.to = date,
                    DateField::Start => self.start = date,
                }
                true
            }
            Err(error) => {
                self.result = None;
                self.error = Some(error);
                false
            }
        }
    }

    fn recalculate(&mut self) {
        self.error = None;
        match self.mode {
            DateMode::Difference => {
                self.result = Some(DateResult::Difference(self.from.difference(self.to)));
            }
            DateMode::AddSubtract => {
                let outcome = match self.operation {
                    DateOperation::Add => self.start.add_offset(self.offset),
                    DateOperation::Subtract => self.start.subtract_offset(self.offset),
                };
                match outcome {
                    Ok(date) => self.result = Some(DateResult::Date(date)),
                    Err(error) => {
                        self.result = None;
                        self.error = Some(error);
                    }
                }
            }
        }
    }
}

enum DateField {
    From,
    To,
    Start,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u8, day: u8) -> Date {
        Date::new(year, month, day).unwrap()
    }

    #[test]
    fn localized_display_expression_and_copy_cover_both_languages() {
        let mut calc = DateCalculator::with_today(date(2024, 1, 1));
        calc.handle(DateAction::SetFrom(date(2024, 1, 1)));
        calc.handle(DateAction::SetTo(date(2024, 1, 2)));
        assert_eq!(calc.display_localized(Language::En), "1 day");
        assert_eq!(calc.display_localized(Language::PtBr), "1 dia");
        assert_eq!(calc.copy_text_localized(Language::PtBr), "1 dia");
        assert_eq!(
            calc.expression_localized(Language::PtBr),
            "2024-01-01 to 2024-01-02 (1 dia total)"
        );

        calc.handle(DateAction::SetTo(date(2025, 3, 4)));
        assert_eq!(
            calc.display_localized(Language::En),
            "1 year, 2 months, 3 days"
        );
        assert_eq!(
            calc.display_localized(Language::PtBr),
            "1 ano, 2 meses, 3 dias"
        );

        calc.handle(DateAction::SetMode(DateMode::AddSubtract));
        calc.handle(DateAction::SetStart(date(2024, 1, 31)));
        calc.handle(DateAction::SetMonths(1));
        calc.handle(DateAction::SetDays(1));
        assert_eq!(
            calc.expression_localized(Language::PtBr),
            "2024-01-31 + 1 mês, 1 dia = 2024-03-01"
        );
        assert_eq!(
            calc.copy_text_localized(Language::En),
            "Friday, March 1, 2024"
        );
        assert_eq!(
            calc.copy_text_localized(Language::PtBr),
            "sexta-feira, 1 de março de 2024"
        );

        calc.handle(DateAction::SetStartText("9999-12-31".to_string()));
        calc.handle(DateAction::SetYears(1));
        assert_eq!(
            calc.display_localized(Language::PtBr),
            "Data fora do intervalo"
        );
    }
}
