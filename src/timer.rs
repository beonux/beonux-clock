// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Timers, of which several can run at the same time.
//!
//! A timer keeps the moment at which it ends, so nothing has to count while it
//! runs. Moments and lengths are in milliseconds.

mod ended;

/// The longest that a timer can still run: a day.
pub const LONGEST: i64 = 86_400_000;
/// The sound of a new timer.
pub const SOUND: &str = "chimes";

/// Whether a timer runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// It ends at this moment.
    Runs(i64),
    /// It stands still with so much left.
    Paused(i64),
}

/// One timer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timer {
    /// A number of its own.
    pub id: u32,
    /// The name that the person gave, or none.
    pub name: String,
    /// How long it was to run.
    pub length: i64,
    /// Whether it runs.
    pub state: State,
    /// The name of its sound, one word.
    pub sound: String,
}

impl Timer {
    /// A timer that starts at `now`.
    pub fn new(id: u32, name: String, length: i64, now: i64) -> Self {
        let length = length.clamp(0, LONGEST);
        Self {
            id,
            name,
            length,
            state: State::Runs(now + length),
            sound: SOUND.into(),
        }
    }

    /// How much is left at `now`. Never less than nothing or more than a day,
    /// even when somebody has set the clock of the computer.
    pub fn left(&self, now: i64) -> i64 {
        match self.state {
            State::Runs(end) => end.saturating_sub(now).clamp(0, LONGEST),
            State::Paused(left) => left,
        }
    }

    /// Whether it runs and has come to its end.
    pub fn is_over(&self, now: i64) -> bool {
        matches!(self.state, State::Runs(end) if end <= now)
    }

    /// Whether it came to its end after `before`, when it was last looked at.
    pub fn rings(&self, before: i64, now: i64) -> bool {
        matches!(self.state, State::Runs(end) if ended::ended(end, before, now))
    }

    /// Stand still, or go on.
    pub fn toggle(&mut self, now: i64) {
        self.state = match self.state {
            State::Runs(_) => State::Paused(self.left(now)),
            State::Paused(left) => State::Runs(now + left),
        };
    }

    /// Run longer. The length grows as well, so that the ring stays true.
    pub fn add(&mut self, more: i64, now: i64) {
        let left = (self.left(now) + more).clamp(0, LONGEST);
        self.length = (self.length + more).clamp(left, LONGEST);
        self.state = match self.state {
            State::Runs(_) => State::Runs(now + left),
            State::Paused(_) => State::Paused(left),
        };
    }
}

/// The order in which timers are shown: the one that ends first, then those
/// that stand still.
pub fn sort(timers: &mut [Timer]) {
    timers.sort_by_key(|timer| match timer.state {
        State::Runs(end) => (0, end, timer.id),
        State::Paused(left) => (1, left, timer.id),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tea() -> Timer {
        Timer::new(1, "Tea".into(), 300_000, 1000)
    }

    #[test]
    fn a_timer_ends_after_its_length() {
        let tea = tea();
        assert_eq!(
            [1000, 301_000 - 1, 301_000, 900_000].map(|now| tea.left(now)),
            [300_000, 1, 0, 0]
        );
        assert_eq!(
            [300_999, 301_000].map(|now| tea.is_over(now)),
            [false, true]
        );
        assert_eq!(tea.left(-LONGEST * 2), LONGEST, "the clock was set back");
        assert_eq!(Timer::new(1, String::new(), LONGEST * 2, 0).length, LONGEST);
    }

    #[test]
    fn a_timer_that_stands_still_loses_nothing() {
        let mut tea = tea();
        tea.toggle(61_000);
        assert_eq!(tea.state, State::Paused(240_000));
        assert_eq!(tea.left(5_000_000), 240_000);
        assert!(!tea.is_over(5_000_000));
        tea.toggle(5_000_000);
        assert_eq!(tea.state, State::Runs(5_240_000));
    }

    #[test]
    fn a_minute_more_counts_from_what_is_left() {
        let mut tea = tea();
        tea.add(60_000, 61_000);
        assert_eq!((tea.length, tea.left(61_000)), (360_000, 300_000));
        tea.toggle(61_000);
        tea.add(60_000, 90_000);
        assert_eq!(tea.state, State::Paused(360_000));
        tea.add(LONGEST, 90_000);
        assert_eq!((tea.length, tea.left(0)), (LONGEST, LONGEST));
        // One that has just ended runs again for this minute.
        let mut over = self::tea();
        over.add(60_000, 900_000);
        assert_eq!(over.left(900_000), 60_000);
    }

    #[test]
    fn the_timer_that_ends_first_stands_first() {
        let paused = Timer {
            id: 1,
            state: State::Paused(5),
            ..tea()
        };
        let late = Timer {
            id: 2,
            state: State::Runs(900),
            ..tea()
        };
        let early = Timer {
            id: 3,
            state: State::Runs(800),
            ..tea()
        };
        let mut timers = [paused, late, early];
        sort(&mut timers);
        assert_eq!(timers.map(|timer| timer.id), [3, 2, 1]);
    }
}
