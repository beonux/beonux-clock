// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The stopwatch, with rounds. Moments and lengths are in milliseconds.

/// The most rounds that are kept.
pub const MOST: usize = 999;

/// A stopwatch.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Watch {
    /// When it was started the last time, if it runs.
    pub since: Option<i64>,
    /// What it had counted before that.
    pub before: i64,
    /// What it showed at the end of each round. The first round comes first.
    pub marks: Vec<i64>,
}

/// How a round compares with the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pace {
    /// None was shorter.
    Fastest,
    /// None was longer.
    Slowest,
    /// There were both.
    Between,
}

impl Watch {
    /// What it shows at `now`.
    pub fn shown(&self, now: i64) -> i64 {
        let runs = self
            .since
            .map_or(0, |since| now.saturating_sub(since).max(0));
        self.before.saturating_add(runs)
    }

    /// Start it, or stop it.
    pub fn toggle(&mut self, now: i64) {
        self.before = self.shown(now);
        self.since = if self.since.is_some() {
            None
        } else {
            Some(now)
        };
    }

    /// End a round, if it runs and has room for one more.
    pub fn mark(&mut self, now: i64) {
        if self.since.is_some() && self.marks.len() < MOST {
            self.marks.push(self.shown(now));
        }
    }

    /// Back to zero, without rounds.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// The length of each round, the first one first.
    pub fn rounds(&self) -> Vec<i64> {
        let starts = std::iter::once(&0).chain(&self.marks);
        self.marks
            .iter()
            .zip(starts)
            .map(|(end, start)| end - start)
            .collect()
    }

    /// How each round compares. With fewer than two rounds there is nothing to say.
    pub fn paces(&self) -> Vec<Pace> {
        let rounds = self.rounds();
        let (least, most) = (rounds.iter().min(), rounds.iter().max());
        rounds
            .iter()
            .map(|round| match round {
                _ if least == most => Pace::Between,
                round if Some(round) == least => Pace::Fastest,
                round if Some(round) == most => Pace::Slowest,
                _ => Pace::Between,
            })
            .collect()
    }
}

/// A length to the hundredth, such as `03:27.46`, with hours when there are any.
///
/// ```
/// assert_eq!(beonux_clock::watch::hundredths(207_469), "03:27.46");
/// ```
pub fn hundredths(length: i64) -> String {
    let length = length.max(0) / 10;
    format!("{}.{:02}", minutes(length / 100), length % 100)
}

/// Seconds as `12:41`, and as `1:02:03` from an hour on.
pub fn minutes(seconds: i64) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stopwatch_counts_only_while_it_runs() {
        let mut watch = Watch::default();
        assert_eq!(watch.shown(500), 0);
        watch.toggle(1000);
        assert_eq!(watch.shown(1500), 500);
        watch.toggle(2000);
        assert_eq!(watch.shown(9000), 1000);
        watch.toggle(9000);
        assert_eq!(watch.shown(9001), 1001);
        assert_eq!(watch.shown(0), 1000, "the clock was set back");
        watch.reset();
        assert_eq!(watch, Watch::default());
    }

    #[test]
    fn each_round_starts_where_the_last_one_ended() {
        let mut watch = Watch::default();
        watch.mark(5);
        assert!(watch.marks.is_empty(), "it does not run");
        watch.toggle(0);
        for now in [100, 150, 350, 450] {
            watch.mark(now);
        }
        assert_eq!(watch.rounds(), [100, 50, 200, 100]);
        assert_eq!(watch.rounds().iter().sum::<i64>(), 450);
        assert_eq!(
            watch.paces(),
            [Pace::Between, Pace::Fastest, Pace::Slowest, Pace::Between]
        );
    }

    #[test]
    fn equal_rounds_are_neither_fast_nor_slow() {
        let watch = |marks: &[i64]| Watch {
            marks: marks.to_vec(),
            ..Watch::default()
        };
        assert_eq!(watch(&[]).paces(), []);
        assert_eq!(watch(&[10]).paces(), [Pace::Between]);
        assert_eq!(watch(&[10, 20]).paces(), [Pace::Between, Pace::Between]);
    }

    #[test]
    fn the_rounds_have_an_end() {
        let mut watch = Watch {
            since: Some(0),
            ..Watch::default()
        };
        (0..1100).for_each(|now| watch.mark(now));
        assert_eq!(watch.marks.len(), MOST);
    }

    #[test]
    fn a_length_is_written_as_on_a_watch() {
        let written = [0, 9, 10, 59_999, 60_000, 3_600_000, 36_061_230, -5].map(hundredths);
        assert_eq!(
            written,
            [
                "00:00.00",
                "00:00.00",
                "00:00.01",
                "00:59.99",
                "01:00.00",
                "1:00:00.00",
                "10:01:01.23",
                "00:00.00"
            ]
        );
    }
}
