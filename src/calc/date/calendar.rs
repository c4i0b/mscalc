use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

pub const MIN_YEAR: i32 = 1;
pub const MAX_YEAR: i32 = 9999;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateError {
    InvalidDate,
    OutOfRange,
}

impl DateError {
    pub fn message(&self) -> &'static str {
        match self {
            Self::InvalidDate => "Invalid date",
            Self::OutOfRange => "Date out of range",
        }
    }
}

impl fmt::Display for DateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl Date {
    pub fn new(year: i32, month: u8, day: u8) -> Result<Self, DateError> {
        if !(MIN_YEAR..=MAX_YEAR).contains(&year) {
            return Err(DateError::OutOfRange);
        }
        let last_day = Self::days_in_month(year, month).ok_or(DateError::InvalidDate)?;
        if day == 0 || day > last_day {
            return Err(DateError::InvalidDate);
        }
        Ok(Self { year, month, day })
    }

    pub fn from_ymd(year: i32, month: u8, day: u8) -> Result<Self, DateError> {
        Self::new(year, month, day)
    }

    pub fn today() -> Self {
        let seconds = unix_now();
        let offset = local_utc_offset_seconds(seconds);
        Self::from_unix_seconds_with_offset(seconds, offset).unwrap_or(Self {
            year: 1970,
            month: 1,
            day: 1,
        })
    }

    pub fn today_with_offset(offset_seconds: i32) -> Result<Self, DateError> {
        Self::from_unix_seconds_with_offset(unix_now(), offset_seconds)
    }

    pub fn from_unix_seconds(seconds: i64) -> Result<Self, DateError> {
        let (year, month, day) = civil_from_days(seconds.div_euclid(86_400));
        if !(i64::from(MIN_YEAR)..=i64::from(MAX_YEAR)).contains(&year) {
            return Err(DateError::OutOfRange);
        }
        Self::new(year as i32, month, day)
    }

    pub fn from_unix_seconds_with_offset(
        seconds: i64,
        offset_seconds: i32,
    ) -> Result<Self, DateError> {
        let local_seconds = seconds
            .checked_add(i64::from(offset_seconds))
            .ok_or(DateError::OutOfRange)?;
        Self::from_unix_seconds(local_seconds)
    }

    pub fn parse(text: &str) -> Result<Self, DateError> {
        let mut parts = text.trim().split('-');
        let year_text = parts.next().ok_or(DateError::InvalidDate)?;
        let month_text = parts.next().ok_or(DateError::InvalidDate)?;
        let day_text = parts.next().ok_or(DateError::InvalidDate)?;
        if parts.next().is_some()
            || year_text.len() != 4
            || month_text.len() != 2
            || day_text.len() != 2
            || !is_digits(year_text)
            || !is_digits(month_text)
            || !is_digits(day_text)
        {
            return Err(DateError::InvalidDate);
        }
        let year = year_text
            .parse::<i32>()
            .map_err(|_| DateError::InvalidDate)?;
        let month = month_text
            .parse::<u8>()
            .map_err(|_| DateError::InvalidDate)?;
        let day = day_text.parse::<u8>().map_err(|_| DateError::InvalidDate)?;
        Self::new(year, month, day)
    }

    pub fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
    }

    pub fn days_in_month(year: i32, month: u8) -> Option<u8> {
        if !(MIN_YEAR..=MAX_YEAR).contains(&year) {
            return None;
        }
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
            4 | 6 | 9 | 11 => Some(30),
            2 if Self::is_leap_year(year) => Some(29),
            2 => Some(28),
            _ => None,
        }
    }

    pub fn add_years(self, years: i32) -> Result<Self, DateError> {
        self.add_years_i64(i64::from(years))
    }

    pub fn add_months(self, months: i32) -> Result<Self, DateError> {
        self.add_months_i64(i64::from(months))
    }

    pub fn add_weeks(self, weeks: i32) -> Result<Self, DateError> {
        self.add_days_i64(i64::from(weeks) * 7)
    }

    pub fn add_days(self, days: i32) -> Result<Self, DateError> {
        self.add_days_i64(i64::from(days))
    }

    pub fn add_offset(self, offset: DateOffset) -> Result<Self, DateError> {
        let mut date = self;
        if offset.years != 0 {
            date = date.add_years_i64(i64::from(offset.years))?;
        }
        if offset.months != 0 {
            date = date.add_months_i64(i64::from(offset.months))?;
        }
        let days = offset.total_days();
        if days != 0 {
            date = date.add_days_i64(days)?;
        }
        Ok(date)
    }

    pub fn subtract_offset(self, offset: DateOffset) -> Result<Self, DateError> {
        let mut date = self;
        let days = offset.total_days();
        if days != 0 {
            date = date.add_days_i64(-days)?;
        }
        if offset.months != 0 {
            date = date.add_months_i64(-i64::from(offset.months))?;
        }
        if offset.years != 0 {
            date = date.add_years_i64(-i64::from(offset.years))?;
        }
        Ok(date)
    }

    pub fn difference(self, other: Self) -> DateDifference {
        let (start, end) = if self <= other {
            (self, other)
        } else {
            (other, self)
        };
        let total_days = days_between(start, end);
        let years = max_years_within(start, end, total_days);
        let pivot = start.add_years_i64(i64::from(years)).unwrap_or(start);
        let months = max_months_within(pivot, end);
        let after_months = pivot.add_months_i64(i64::from(months)).unwrap_or(pivot);
        let remaining_days = days_between(after_months, end) as i32;
        let weeks = remaining_days / 7;
        let days = remaining_days % 7;
        DateDifference {
            years,
            months,
            weeks,
            days,
            total_days,
        }
    }

    pub fn days_between(self, other: Self) -> i64 {
        days_between(self, other)
    }

    pub fn weekday(self) -> Weekday {
        let serial = days_from_civil(self.year, self.month, self.day);
        Weekday::from_index(((serial + 4).rem_euclid(7)) as u8).unwrap_or(Weekday::Sunday)
    }

    fn add_years_i64(self, years: i64) -> Result<Self, DateError> {
        let target_year = i64::from(self.year) + years;
        if !(i64::from(MIN_YEAR)..=i64::from(MAX_YEAR)).contains(&target_year) {
            return Err(DateError::OutOfRange);
        }
        let year = target_year as i32;
        let day = self
            .day
            .min(Self::days_in_month(year, self.month).ok_or(DateError::InvalidDate)?);
        Self::new(year, self.month, day)
    }

    fn add_months_i64(self, months: i64) -> Result<Self, DateError> {
        let total = i64::from(self.year) * 12 + i64::from(self.month) - 1 + months;
        let year = total.div_euclid(12);
        let month = total.rem_euclid(12) as u8 + 1;
        if !(i64::from(MIN_YEAR)..=i64::from(MAX_YEAR)).contains(&year) {
            return Err(DateError::OutOfRange);
        }
        let year = year as i32;
        let day = self
            .day
            .min(Self::days_in_month(year, month).ok_or(DateError::InvalidDate)?);
        Self::new(year, month, day)
    }

    fn add_days_i64(self, days: i64) -> Result<Self, DateError> {
        let serial = days_from_civil(self.year, self.month, self.day)
            .checked_add(days)
            .ok_or(DateError::OutOfRange)?;
        let (year, month, day) = civil_from_days(serial);
        if !(i64::from(MIN_YEAR)..=i64::from(MAX_YEAR)).contains(&year) {
            return Err(DateError::OutOfRange);
        }
        Self::new(year as i32, month, day)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weekday {
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

impl Weekday {
    pub const ALL: [Weekday; 7] = [
        Weekday::Sunday,
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
    ];

    pub fn from_index(index: u8) -> Option<Self> {
        Self::ALL.get(usize::from(index)).copied()
    }

    pub fn index(self) -> u8 {
        match self {
            Self::Sunday => 0,
            Self::Monday => 1,
            Self::Tuesday => 2,
            Self::Wednesday => 3,
            Self::Thursday => 4,
            Self::Friday => 5,
            Self::Saturday => 6,
        }
    }

    pub fn offset_from(self, start: Self) -> u8 {
        (self.index() + 7 - start.index()) % 7
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(unix)]
fn local_utc_offset_seconds(utc_seconds: i64) -> i32 {
    use std::ffi::{c_char, c_int, c_long};

    #[repr(C)]
    struct Tm {
        tm_sec: c_int,
        tm_min: c_int,
        tm_hour: c_int,
        tm_mday: c_int,
        tm_mon: c_int,
        tm_year: c_int,
        tm_wday: c_int,
        tm_yday: c_int,
        tm_isdst: c_int,
        tm_gmtoff: c_long,
        tm_zone: *const c_char,
    }

    unsafe extern "C" {
        fn localtime_r(timep: *const c_long, result: *mut Tm) -> *mut Tm;
    }

    #[allow(clippy::unnecessary_cast)] // time_t is c_long on Unix targets.
    let time = utc_seconds as c_long;
    let mut tm = std::mem::MaybeUninit::<Tm>::uninit();
    let result = unsafe { localtime_r(&time, tm.as_mut_ptr()) };
    if result.is_null() {
        return 0;
    }
    let offset = unsafe { tm.assume_init().tm_gmtoff };
    offset as i32
}

#[cfg(not(unix))]
fn local_utc_offset_seconds(_utc_seconds: i64) -> i32 {
    0
}

fn days_from_civil(year: i32, month: u8, day: u8) -> i64 {
    let mut y = i64::from(year);
    let m = i64::from(month);
    if m <= 2 {
        y -= 1;
    }
    let era = if y >= 0 { y } else { y - 399 }.div_euclid(400);
    let yoe = y - era * 400;
    let month_index = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * month_index + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(days: i64) -> (i64, u8, u8) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 }.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
    let month = (if mp < 10 { mp + 3 } else { mp - 9 }) as u8;
    let year = y + i64::from(month <= 2);
    (year, month, day)
}

fn days_between(start: Date, end: Date) -> i64 {
    days_from_civil(end.year, end.month, end.day)
        - days_from_civil(start.year, start.month, start.day)
}

fn max_years_within(start: Date, end: Date, total_days: i64) -> i32 {
    let range_limit = i64::from(MAX_YEAR - start.year);
    let max_candidate = range_limit.min(total_days / 365) as i32;
    let mut low = 0;
    let mut high = max_candidate;
    while low < high {
        let mid = low + (high - low + 1) / 2;
        if start.add_years(mid).is_ok_and(|date| date <= end) {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    low
}

fn max_months_within(start: Date, end: Date) -> i32 {
    let mut low = 0;
    let mut high = 11;
    while low < high {
        let mid = low + (high - low + 1) / 2;
        if start.add_months(mid).is_ok_and(|date| date <= end) {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    low
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DateOffset {
    pub years: i32,
    pub months: i32,
    pub weeks: i32,
    pub days: i32,
}

impl DateOffset {
    pub const MAX_COMPONENT: i32 = 999;
    pub const ZERO: Self = Self {
        years: 0,
        months: 0,
        weeks: 0,
        days: 0,
    };

    pub const fn clamp_component(value: i32) -> i32 {
        if value < 0 {
            0
        } else if value > Self::MAX_COMPONENT {
            Self::MAX_COMPONENT
        } else {
            value
        }
    }

    pub const fn new(years: i32, months: i32, weeks: i32, days: i32) -> Self {
        Self {
            years: Self::clamp_component(years),
            months: Self::clamp_component(months),
            weeks: Self::clamp_component(weeks),
            days: Self::clamp_component(days),
        }
    }

    pub fn is_zero(self) -> bool {
        self == Self::ZERO
    }

    pub fn total_days(self) -> i64 {
        i64::from(self.days) + i64::from(self.weeks) * 7
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateDifference {
    pub years: i32,
    pub months: i32,
    pub weeks: i32,
    pub days: i32,
    pub total_days: i64,
}

impl DateDifference {
    pub fn is_zero(&self) -> bool {
        self.years == 0 && self.months == 0 && self.weeks == 0 && self.days == 0
    }

    pub fn is_diff_in_days(&self) -> bool {
        self.years == 0 && self.months == 0 && self.weeks == 0
    }
}
