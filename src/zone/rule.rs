// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The rule at the end of a zone file, such as `GMT0BST,M3.5.0/1,M10.5.0`.

use super::Shown;
use crate::day::{is_leap, weekday, Date, SECONDS};

/// A day of each year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Yearly {
    /// `M3.5.0`: month, week (5 is the last one) and day of the week from Sunday.
    Week(i64, i64, i64),
    /// `J60`: from 1 to 365, and 29 February is never counted.
    Fixed(i64),
    /// `59`: from 0 to 365.
    Counted(i64),
}

/// When clocks change to something else, each year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Change {
    day: Yearly,
    /// Seconds after midnight, by the clock that is valid before.
    second: i64,
    to: Shown,
}

/// What clocks do each year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Rule {
    winter: Shown,
    summer: Option<[Change; 2]>,
}

/// What is left of the text.
struct Rest<'a>(&'a str);

impl<'a> Rest<'a> {
    fn take(&mut self, is_part: impl Fn(char) -> bool) -> &'a str {
        let end = self
            .0
            .find(|letter| !is_part(letter))
            .unwrap_or(self.0.len());
        let (part, rest) = self.0.split_at(end);
        self.0 = rest;
        part
    }

    fn has(&mut self, letter: char) -> bool {
        self.0
            .strip_prefix(letter)
            .map(|rest| self.0 = rest)
            .is_some()
    }

    /// The short name of a time, such as `GMT` or `<+03>`.
    fn name(&mut self) -> Option<()> {
        let name = if self.has('<') {
            let name = self.take(|letter| letter != '>');
            self.has('>').then_some(name)?
        } else {
            self.take(|letter| letter.is_ascii_alphabetic())
        };
        (name.len() >= 3).then_some(())
    }

    fn number(&mut self, most: i64) -> Option<i64> {
        let digits = self.take(|letter| letter.is_ascii_digit());
        digits.parse().ok().filter(|&number| number <= most)
    }

    /// Hours, and minutes and seconds if they are there, in seconds.
    fn time(&mut self) -> Option<i64> {
        let sign = if self.has('-') { -1 } else { 1 };
        self.has('+');
        let mut sum = self.number(167)? * 3600;
        for unit in [60, 1] {
            if self.has(':') {
                sum += self.number(59)? * unit;
            }
        }
        Some(sign * sum)
    }

    fn day(&mut self) -> Option<Yearly> {
        if self.has('J') {
            return self.number(365).filter(|&day| day > 0).map(Yearly::Fixed);
        }
        if self.has('M') {
            return self.week();
        }
        self.number(365).map(Yearly::Counted)
    }

    /// Month, week and day of the week, such as `3.5.0`.
    fn week(&mut self) -> Option<Yearly> {
        let month = self.number(12).filter(|&month| month > 0)?;
        let week = self.has('.').then(|| self.number(5))??;
        let of_week = self.has('.').then(|| self.number(6))??;
        (week > 0).then_some(Yearly::Week(month, week, of_week))
    }

    fn change(&mut self, to: Shown) -> Option<Change> {
        let day = self.has(',').then(|| self.day())??;
        let second = if self.has('/') {
            self.time()?
        } else {
            2 * 3600
        };
        Some(Change { day, second, to })
    }
}

impl Yearly {
    fn number(self, year: i64) -> i64 {
        let first = Date {
            year,
            month: 1,
            day: 1,
        }
        .number();
        match self {
            Self::Counted(day) => first + day,
            Self::Fixed(day) => first + day - 1 + i64::from(is_leap(year) && day > 59),
            Self::Week(month, week, of_week) => {
                let start = Date {
                    year,
                    month,
                    day: 1,
                }
                .number();
                let end = Date {
                    year: year + month / 12,
                    month: month % 12 + 1,
                    day: 1,
                }
                .number();
                // The rule counts from Sunday, and `weekday` from Monday.
                let ahead = (of_week + 6 - i64::from(weekday(start))).rem_euclid(7);
                let day = start + ahead + 7 * (week - 1);
                if day < end {
                    day
                } else {
                    day - 7
                }
            }
        }
    }
}

impl Rule {
    pub(super) fn read(text: &str) -> Option<Self> {
        let mut rest = Rest(text);
        rest.name()?;
        let winter = Shown {
            // The rule says how far universal time is ahead.
            offset: -rest.time()?,
            summer: false,
        };
        if rest.0.is_empty() {
            return Some(Self {
                winter,
                summer: None,
            });
        }
        rest.name()?;
        let offset = if rest.0.starts_with(',') {
            winter.offset + 3600
        } else {
            -rest.time()?
        };
        let to_summer = rest.change(Shown {
            offset,
            summer: true,
        })?;
        let to_winter = rest.change(winter)?;
        rest.0.is_empty().then_some(Self {
            winter,
            summer: Some([to_summer, to_winter]),
        })
    }

    pub(super) fn at(&self, moment: i64) -> Shown {
        let Some([to_summer, to_winter]) = self.summer else {
            return self.winter;
        };
        let year = Date::from_number(moment.div_euclid(SECONDS)).year;
        // The last change before the moment decides. It may be one of the year before.
        let mut last = (i64::MIN, self.winter);
        for year in year - 1..=year + 1 {
            for (change, before) in [(to_summer, self.winter), (to_winter, to_summer.to)] {
                let shown = change.day.number(year) * SECONDS + change.second;
                let when = shown - before.offset;
                if when <= moment && when >= last.0 {
                    last = (when, change.to);
                }
            }
        }
        last.1
    }
}
