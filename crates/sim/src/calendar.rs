//! Julian calendar in whole minutes since midnight on 1 January 1400.
use serde::{Deserialize, Serialize};

const EPOCH_YEAR: i32 = 1400;
pub const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Time(pub i64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Date {
    pub year: i32,
    /// 1 to 12.
    pub month: u32,
    pub day: u32,
}

fn leap(year: i32) -> bool {
    year % 4 == 0
}
fn days_in(year: i32, month: u32) -> u32 {
    match month {
        2 if leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Time {
    pub const DAY: i64 = 24 * 60;
    pub fn at(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> Self {
        assert!(year >= EPOCH_YEAR && (1..=12).contains(&month) && day >= 1);
        assert!(day <= days_in(year, month) && hour < 24 && minute < 60);
        let years: i64 = (EPOCH_YEAR..year).map(|y| 365 + leap(y) as i64).sum();
        let months: i64 = (1..month).map(|m| days_in(year, m) as i64).sum();
        Time((years + months + day as i64 - 1) * Self::DAY + (hour * 60 + minute) as i64)
    }
    pub fn date(self) -> Date {
        let mut days = self.0.div_euclid(Self::DAY);
        let mut year = EPOCH_YEAR;
        while days >= 365 + leap(year) as i64 {
            days -= 365 + leap(year) as i64;
            year += 1;
        }
        let mut month = 1;
        while days >= days_in(year, month) as i64 {
            days -= days_in(year, month) as i64;
            month += 1;
        }
        Date {
            year,
            month,
            day: days as u32 + 1,
        }
    }
    pub fn minute_of_day(self) -> u32 {
        self.0.rem_euclid(Self::DAY) as u32
    }
    pub fn plus_minutes(self, m: i64) -> Self {
        Time(self.0 + m)
    }
    pub fn plus_days(self, d: i64) -> Self {
        Time(self.0 + d * Self::DAY)
    }
    pub fn hour(self) -> u32 {
        self.minute_of_day() / 60
    }
    pub fn year(self) -> i32 {
        self.date().year
    }
}
impl std::fmt::Display for Date {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {} {}",
            self.day,
            MONTHS[self.month as usize - 1],
            self.year
        )
    }
}
