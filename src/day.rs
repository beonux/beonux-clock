// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Days of the calendar, counted from 1 January 1970.

/// How many seconds a day has.
pub const SECONDS: i64 = 86_400;

/// A day of the calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    /// The year, such as 2026.
    pub year: i64,
    /// The month, from 1 to 12.
    pub month: i64,
    /// The day of the month, from 1.
    pub day: i64,
}

/// Days from 1 March of year 0 to 1 January 1970.
const TO_1970: i64 = 719_468;
/// Days in 400 years, after which the calendar repeats.
const CYCLE: i64 = 146_097;

impl Date {
    /// How many days this date is after 1 January 1970.
    ///
    /// ```
    /// use beonux_clock::day::Date;
    /// assert_eq!(Date { year: 1970, month: 1, day: 2 }.number(), 1);
    /// ```
    pub fn number(self) -> i64 {
        // A year that begins in March has its extra day at its end.
        let year = self.year - i64::from(self.month <= 2);
        let month = (self.month + 9) % 12;
        let of_year = (153 * month + 2) / 5 + self.day - 1;
        year.div_euclid(400) * CYCLE + year.rem_euclid(400) * 365 + year.rem_euclid(400) / 4
            - year.rem_euclid(400) / 100
            + of_year
            - TO_1970
    }

    /// The date that is `number` days after 1 January 1970.
    pub fn from_number(number: i64) -> Self {
        let shifted = number + TO_1970;
        let of_cycle = shifted.rem_euclid(CYCLE);
        let of_era = (of_cycle - of_cycle / 1460 + of_cycle / 36_524 - of_cycle / 146_096) / 365;
        let of_year = of_cycle - (365 * of_era + of_era / 4 - of_era / 100);
        let month = (5 * of_year + 2) / 153;
        let calendar = if month < 10 { month + 3 } else { month - 9 };
        Self {
            year: shifted.div_euclid(CYCLE) * 400 + of_era + i64::from(calendar <= 2),
            month: calendar,
            day: of_year - (153 * month + 2) / 5 + 1,
        }
    }
}

/// The day of the week of day `number`: 0 is Monday and 6 is Sunday.
pub fn weekday(number: i64) -> u8 {
    (number + 3).rem_euclid(7) as u8
}

/// Whether `year` has 366 days.
pub fn is_leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_day_has_one_date_and_every_date_one_day() {
        let mut before = Date::from_number(-800_000);
        for number in -799_999..800_000 {
            let date = Date::from_number(number);
            assert_eq!(date.number(), number);
            assert!(date > before, "{date:?} comes after {before:?}");
            before = date;
        }
    }

    #[test]
    fn a_known_day_has_its_date_and_weekday() {
        let days = [
            (0, (1970, 1, 1), 3),
            (-1, (1969, 12, 31), 2),
            (20_818, (2026, 12, 31), 3),
            (11_016, (2000, 2, 29), 1),
        ];
        for (number, (year, month, day), week) in days {
            assert_eq!(Date::from_number(number), Date { year, month, day });
            assert_eq!(weekday(number), week);
        }
    }

    #[test]
    fn a_year_is_longer_when_the_next_one_starts_a_day_later() {
        for year in 1600..2500 {
            let first = |year| {
                Date {
                    year,
                    month: 1,
                    day: 1,
                }
                .number()
            };
            assert_eq!(first(year + 1) - first(year) == 366, is_leap(year));
        }
    }
}
