use super::calculator::DateAction;
use super::calendar::{Date, DateError, MAX_YEAR, MIN_YEAR, Weekday};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CalendarMonth {
    pub year: i32,
    pub month: u8,
}

impl CalendarMonth {
    pub fn new(year: i32, month: u8) -> Result<Self, DateError> {
        if !(MIN_YEAR..=MAX_YEAR).contains(&year) {
            return Err(DateError::OutOfRange);
        }
        if !(1..=12).contains(&month) {
            return Err(DateError::InvalidDate);
        }
        Ok(Self { year, month })
    }

    pub fn from_date(date: Date) -> Self {
        Self {
            year: date.year,
            month: date.month,
        }
    }

    pub fn days_in_month(self) -> u8 {
        Date::days_in_month(self.year, self.month).unwrap_or(30)
    }

    pub fn first_weekday(self) -> Weekday {
        Date::new(self.year, self.month, 1)
            .map(Date::weekday)
            .unwrap_or(Weekday::Sunday)
    }

    pub fn prev_month(self) -> Result<Self, DateError> {
        self.add_months(-1)
    }

    pub fn next_month(self) -> Result<Self, DateError> {
        self.add_months(1)
    }

    pub fn prev_year(self) -> Result<Self, DateError> {
        let year = self.year - 1;
        if year < MIN_YEAR {
            return Err(DateError::OutOfRange);
        }
        Self::new(year, self.month)
    }

    pub fn next_year(self) -> Result<Self, DateError> {
        let year = self.year + 1;
        if year > MAX_YEAR {
            return Err(DateError::OutOfRange);
        }
        Self::new(year, self.month)
    }

    pub fn grid(self, week_start: Weekday) -> MonthGrid {
        let first = self.first_weekday();
        let leading = usize::from(first.offset_from(week_start));
        let days = self.days_in_month();
        let mut cells = [[None; 7]; 6];
        for day in 1..=days {
            let index = leading + usize::from(day - 1);
            if let Some(cell) = cells
                .get_mut(index / 7)
                .and_then(|row| row.get_mut(index % 7))
            {
                *cell = Some(day);
            }
        }
        MonthGrid {
            year: self.year,
            month: self.month,
            week_start,
            first_weekday: first,
            cells,
        }
    }

    fn add_months(self, months: i32) -> Result<Self, DateError> {
        let total = i64::from(self.year) * 12 + i64::from(self.month) - 1 + i64::from(months);
        let year = total.div_euclid(12);
        let month = total.rem_euclid(12) as u8 + 1;
        if !(i64::from(MIN_YEAR)..=i64::from(MAX_YEAR)).contains(&year) {
            return Err(DateError::OutOfRange);
        }
        Self::new(year as i32, month)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonthGrid {
    pub year: i32,
    pub month: u8,
    pub week_start: Weekday,
    pub first_weekday: Weekday,
    pub cells: [[Option<u8>; 7]; 6],
}

impl MonthGrid {
    pub fn weekdays(&self) -> [Weekday; 7] {
        let mut weekdays = [Weekday::Sunday; 7];
        for (index, weekday) in weekdays.iter_mut().enumerate() {
            let value = (self.week_start.index() + index as u8) % 7;
            *weekday = Weekday::from_index(value).unwrap_or(Weekday::Sunday);
        }
        weekdays
    }

    pub fn date(&self, day: u8) -> Option<Date> {
        Date::new(self.year, self.month, day).ok()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DatePickerField {
    From,
    To,
    Start,
}

impl DatePickerField {
    pub fn action(self, date: Date) -> DateAction {
        match self {
            Self::From => DateAction::SetFrom(date),
            Self::To => DateAction::SetTo(date),
            Self::Start => DateAction::SetStart(date),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarPicker {
    open: Option<DatePickerField>,
    visible: CalendarMonth,
    today: Date,
}

impl CalendarPicker {
    pub fn new(today: Date) -> Self {
        Self {
            open: None,
            visible: CalendarMonth::from_date(today),
            today,
        }
    }

    pub fn today(&self) -> Date {
        self.today
    }

    pub fn open_field(&self) -> Option<DatePickerField> {
        self.open
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub fn is_open_for(&self, field: DatePickerField) -> bool {
        self.open == Some(field)
    }

    pub fn visible(&self) -> CalendarMonth {
        self.visible
    }

    pub fn open_for(&mut self, field: DatePickerField, date: Date) {
        self.open = Some(field);
        self.visible = CalendarMonth::from_date(date);
    }

    pub fn toggle_for(&mut self, field: DatePickerField, date: Date) {
        if self.is_open_for(field) {
            self.close();
        } else {
            self.open_for(field, date);
        }
    }

    pub fn close(&mut self) {
        self.open = None;
    }

    pub fn show_month(&mut self, month: CalendarMonth) {
        self.visible = month;
    }

    pub fn show_today(&mut self) -> bool {
        let month = CalendarMonth::from_date(self.today);
        if self.visible == month {
            false
        } else {
            self.visible = month;
            true
        }
    }

    pub fn prev_month(&mut self) -> bool {
        match self.visible.prev_month() {
            Ok(month) => {
                self.visible = month;
                true
            }
            Err(_) => false,
        }
    }

    pub fn next_month(&mut self) -> bool {
        match self.visible.next_month() {
            Ok(month) => {
                self.visible = month;
                true
            }
            Err(_) => false,
        }
    }

    pub fn prev_year(&mut self) -> bool {
        match self.visible.prev_year() {
            Ok(month) => {
                self.visible = month;
                true
            }
            Err(_) => false,
        }
    }

    pub fn next_year(&mut self) -> bool {
        match self.visible.next_year() {
            Ok(month) => {
                self.visible = month;
                true
            }
            Err(_) => false,
        }
    }

    pub fn grid(&self, week_start: Weekday) -> MonthGrid {
        self.visible.grid(week_start)
    }

    pub fn select_day(&mut self, day: u8) -> Option<(DatePickerField, Date)> {
        let field = self.open?;
        let date = Date::new(self.visible.year, self.visible.month, day).ok()?;
        self.open = None;
        Some((field, date))
    }

    pub fn select_date(&mut self, date: Date) -> Option<(DatePickerField, Date)> {
        let field = self.open?;
        self.open = None;
        Some((field, date))
    }

    pub fn select_today(&mut self) -> Option<(DatePickerField, Date)> {
        let field = self.open?;
        self.visible = CalendarMonth::from_date(self.today);
        self.open = None;
        Some((field, self.today))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u8, day: u8) -> Date {
        Date::new(year, month, day).unwrap()
    }

    #[test]
    fn weekdays_match_gregorian_calendar() {
        assert_eq!(date(1970, 1, 1).weekday(), Weekday::Thursday);
        assert_eq!(date(2024, 1, 1).weekday(), Weekday::Monday);
        assert_eq!(date(2024, 2, 29).weekday(), Weekday::Thursday);
        assert_eq!(date(2023, 12, 31).weekday(), Weekday::Sunday);
        assert_eq!(date(2000, 2, 29).weekday(), Weekday::Tuesday);
        assert_eq!(Weekday::Monday.offset_from(Weekday::Sunday), 1);
        assert_eq!(Weekday::Sunday.offset_from(Weekday::Monday), 6);
        assert_eq!(Weekday::Tuesday.offset_from(Weekday::Tuesday), 0);
    }

    #[test]
    fn month_grid_has_six_rows_and_respects_leap_years() {
        let february = CalendarMonth::new(2024, 2).unwrap();
        assert_eq!(february.days_in_month(), 29);
        assert_eq!(february.first_weekday(), Weekday::Thursday);
        let grid = february.grid(Weekday::Sunday);
        assert_eq!(grid.cells.len(), 6);
        assert!(grid.cells.iter().all(|row| row.len() == 7));
        assert_eq!(
            &grid.cells[0],
            &[None, None, None, None, Some(1), Some(2), Some(3)]
        );
        assert_eq!(
            &grid.cells[4],
            &[Some(25), Some(26), Some(27), Some(28), Some(29), None, None]
        );
        assert_eq!(&grid.cells[5], &[None; 7]);
        assert_eq!(grid.date(29), Some(date(2024, 2, 29)));
        assert_eq!(grid.date(30), None);

        let february_2023 = CalendarMonth::new(2023, 2).unwrap();
        assert_eq!(february_2023.days_in_month(), 28);
        let grid = february_2023.grid(Weekday::Monday);
        assert_eq!(grid.first_weekday, Weekday::Wednesday);
        assert_eq!(
            &grid.cells[0],
            &[None, None, Some(1), Some(2), Some(3), Some(4), Some(5)]
        );
        assert_eq!(grid.weekdays()[0], Weekday::Monday);
        assert_eq!(grid.weekdays()[6], Weekday::Sunday);
    }

    #[test]
    fn month_and_year_navigation_clamps_at_calendar_bounds() {
        let month = CalendarMonth::new(2024, 1).unwrap();
        assert_eq!(
            month.prev_month(),
            Ok(CalendarMonth::new(2023, 12).unwrap())
        );
        assert_eq!(month.next_month(), Ok(CalendarMonth::new(2024, 2).unwrap()));
        assert_eq!(month.prev_year(), Ok(CalendarMonth::new(2023, 1).unwrap()));
        assert_eq!(month.next_year(), Ok(CalendarMonth::new(2025, 1).unwrap()));

        let min = CalendarMonth::new(MIN_YEAR, 1).unwrap();
        assert_eq!(min.prev_month(), Err(DateError::OutOfRange));
        assert_eq!(min.prev_year(), Err(DateError::OutOfRange));
        let max = CalendarMonth::new(MAX_YEAR, 12).unwrap();
        assert_eq!(max.next_month(), Err(DateError::OutOfRange));
        assert_eq!(max.next_year(), Err(DateError::OutOfRange));
        assert_eq!(CalendarMonth::new(2024, 0), Err(DateError::InvalidDate));
        assert_eq!(CalendarMonth::new(2024, 13), Err(DateError::InvalidDate));
        assert_eq!(CalendarMonth::new(0, 1), Err(DateError::OutOfRange));
    }

    #[test]
    fn picker_tracks_open_field_visible_month_and_selection() {
        let today = date(2024, 1, 15);
        let mut picker = CalendarPicker::new(today);
        assert!(!picker.is_open());
        assert_eq!(picker.visible(), CalendarMonth::from_date(today));

        picker.toggle_for(DatePickerField::From, date(2024, 2, 29));
        assert_eq!(picker.open_field(), Some(DatePickerField::From));
        assert_eq!(
            picker.visible(),
            CalendarMonth::from_date(date(2024, 2, 29))
        );

        assert!(picker.next_month());
        assert_eq!(picker.visible().month, 3);
        assert!(picker.prev_month());
        assert!(picker.prev_month());
        assert_eq!(picker.visible().year, 2024);
        assert_eq!(picker.visible().month, 1);
        assert!(picker.prev_month());
        assert_eq!(picker.visible(), CalendarMonth::new(2023, 12).unwrap());
        assert!(picker.next_year());
        assert_eq!(picker.visible().year, 2024);
        assert!(picker.next_month());
        assert_eq!(picker.visible(), CalendarMonth::new(2025, 1).unwrap());

        picker.open_for(DatePickerField::To, date(2024, 4, 10));
        assert_eq!(picker.open_field(), Some(DatePickerField::To));
        assert_eq!(picker.select_day(31), None);
        assert_eq!(picker.open_field(), Some(DatePickerField::To));
        assert_eq!(
            picker.select_day(30),
            Some((DatePickerField::To, date(2024, 4, 30)))
        );
        assert!(!picker.is_open());

        picker.toggle_for(DatePickerField::Start, date(2024, 4, 30));
        picker.toggle_for(DatePickerField::Start, date(2024, 4, 30));
        assert!(!picker.is_open());

        picker.open_for(DatePickerField::From, date(2024, 4, 30));
        assert_eq!(
            picker.select_date(date(2024, 5, 1)),
            Some((DatePickerField::From, date(2024, 5, 1)))
        );
        assert!(!picker.is_open());
    }

    #[test]
    fn picker_today_shortcut_jumps_to_and_selects_today() {
        let today = date(2024, 1, 15);
        let mut picker = CalendarPicker::new(today);
        assert_eq!(picker.select_today(), None);

        picker.open_for(DatePickerField::To, date(2024, 6, 20));
        assert!(picker.next_month());
        assert_eq!(picker.visible().year, 2024);
        assert_eq!(picker.visible().month, 7);
        assert!(picker.show_today());
        assert_eq!(picker.visible(), CalendarMonth::from_date(today));
        assert!(!picker.show_today());
        assert!(picker.is_open());

        assert!(picker.next_year());
        assert_eq!(picker.select_today(), Some((DatePickerField::To, today)));
        assert!(!picker.is_open());
        assert_eq!(picker.visible(), CalendarMonth::from_date(today));
    }

    #[test]
    fn picker_field_maps_to_date_actions() {
        let target = date(2024, 6, 7);
        assert_eq!(
            DatePickerField::From.action(target),
            DateAction::SetFrom(target)
        );
        assert_eq!(
            DatePickerField::To.action(target),
            DateAction::SetTo(target)
        );
        assert_eq!(
            DatePickerField::Start.action(target),
            DateAction::SetStart(target)
        );
    }
}
