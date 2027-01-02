// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Time zones, as Linux keeps them (RFC 9636).
//!
//! A file lists the moments at which clocks were changed, and ends with a rule
//! for all later years. Files come from the system, but a wrong one only gives
//! `None` and never stops the program.

mod rule;

use crate::day;
use rule::Rule;

/// What clocks show in a zone at some moment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    /// Seconds that clocks are ahead of universal time.
    pub offset: i64,
    /// Whether it is summer time.
    pub summer: bool,
}

impl Shown {
    /// Read the six bytes of one kind. No clock is more than two days ahead or behind.
    fn read(kind: &[u8]) -> Option<Self> {
        let offset = number(&kind[..4]);
        let summer = kind[4] != 0;
        (offset.abs() <= 2 * day::SECONDS).then_some(Self { offset, summer })
    }
}

/// A time zone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Zone {
    /// When clocks were changed, and to what. Earlier moments come first.
    changes: Vec<(i64, Shown)>,
    /// What clocks showed before the first change.
    first: Shown,
    /// What clocks do after the last change.
    rule: Option<Rule>,
}

/// The numbers at the start of a part of the file.
struct Head {
    later: bool,
    moments: usize,
    kinds: usize,
    /// Bytes of the parts that are not read: names, leap seconds and marks.
    after: usize,
}

const HEAD: usize = 44;
/// No zone has more changes or kinds than this. The largest file has 236 changes.
const MOST: usize = 4096;

fn number(bytes: &[u8]) -> i64 {
    let first = i64::from(bytes[0] as i8);
    bytes[1..]
        .iter()
        .fold(first, |sum, &byte| (sum << 8) | i64::from(byte))
}

impl Head {
    fn read(bytes: &[u8], width: usize) -> Option<Self> {
        let is_zone = |head: &&[u8]| head.starts_with(b"TZif");
        let head = bytes.get(..HEAD).filter(is_zone)?;
        let count = |place: usize| {
            let at = 20 + 4 * place;
            usize::try_from(number(&head[at..at + 4]))
                .ok()
                .filter(|&count| count <= MOST)
        };
        let counts = (0..6).map(count).collect::<Option<Vec<_>>>()?;
        Some(Self {
            later: head[4] >= b'2',
            moments: counts[3],
            kinds: counts[4],
            // Two marks for each kind, leap seconds, and the names.
            after: counts[0] + counts[1] + counts[2] * (width + 4) + counts[5],
        })
    }

    fn bytes(&self, width: usize) -> usize {
        HEAD + self.moments * (width + 1) + self.kinds * 6 + self.after
    }
}

impl Zone {
    /// Universal time.
    pub fn universal() -> Self {
        Self {
            changes: Vec::new(),
            first: Shown::default(),
            rule: None,
        }
    }

    /// The zone of a rule alone, as in `TZ` or at the end of a file.
    pub fn from_rule(text: &str) -> Option<Self> {
        let rule = Rule::read(text)?;
        Some(Self {
            changes: Vec::new(),
            first: rule.at(0),
            rule: Some(rule),
        })
    }

    /// Read the file of a zone, such as `/usr/share/zoneinfo/Europe/London`.
    pub fn read(file: &[u8]) -> Option<Self> {
        let short = Head::read(file, 4)?;
        if !short.later {
            return Self::part(file, &short, 4);
        }
        // The first part is for old programs. The second one has the same with longer numbers.
        let part = file.get(short.bytes(4)..)?;
        let head = Head::read(part, 8)?;
        let mut zone = Self::part(part, &head, 8)?;
        let end = part.get(head.bytes(8)..).unwrap_or_default();
        zone.rule = Self::last_rule(end)?;
        Some(zone)
    }

    /// The rule at the end of a file, if there is one.
    fn last_rule(end: &[u8]) -> Option<Option<Rule>> {
        match std::str::from_utf8(end).ok()?.trim_matches('\n') {
            "" => Some(None),
            text => Rule::read(text).map(Some),
        }
    }

    fn part(part: &[u8], head: &Head, width: usize) -> Option<Self> {
        let part = part.get(HEAD..head.bytes(width))?;
        let (moments, rest) = part.split_at(head.moments * width);
        let (which, rest) = rest.split_at(head.moments);
        let kinds = rest[..head.kinds * 6]
            .chunks(6)
            .map(Shown::read)
            .collect::<Option<Vec<_>>>()?;
        let changes = moments
            .chunks(width)
            .zip(which)
            .map(|(moment, &kind)| Some((number(moment), *kinds.get(usize::from(kind))?)))
            .collect::<Option<Vec<_>>>()?;
        changes
            .is_sorted_by(|one, next| one.0 < next.0)
            .then_some(())?;
        Some(Self {
            changes,
            first: *kinds.first()?,
            rule: None,
        })
    }

    /// What clocks show at `moment`.
    pub fn at(&self, moment: i64) -> Shown {
        let passed = self.changes.partition_point(|change| change.0 <= moment);
        if passed == self.changes.len() {
            if let Some(rule) = &self.rule {
                return rule.at(moment);
            }
        }
        passed
            .checked_sub(1)
            .map_or(self.first, |last| self.changes[last].1)
    }

    /// The day that clocks show at `moment`, and the seconds since its midnight.
    pub fn local(&self, moment: i64) -> (i64, i64) {
        let shown = moment.saturating_add(self.at(moment).offset);
        (
            shown.div_euclid(day::SECONDS),
            shown.rem_euclid(day::SECONDS),
        )
    }

    /// When clocks show `second` of `day`. In the hour that comes twice this is
    /// the first time. In the hour that is left out it is as much later as the
    /// clocks go forward.
    pub fn moment(&self, day: i64, second: i64) -> i64 {
        let shown = day.saturating_mul(day::SECONDS).saturating_add(second);
        let before = self.at(shown.saturating_sub(day::SECONDS)).offset;
        let after = self.at(shown.saturating_add(day::SECONDS)).offset;
        [before.max(after), before.min(after)]
            .into_iter()
            .map(|offset| (shown.saturating_sub(offset), offset))
            .find(|&(moment, offset)| self.at(moment).offset == offset)
            .map_or(shown.saturating_sub(before), |found| found.0)
    }

    /// The next moment after `moment` at which clocks are changed, within a year.
    pub fn next_change(&self, moment: i64) -> Option<i64> {
        let now = self.at(moment).offset;
        let is_changed = |later: &i64| self.at(*later).offset != now;
        let (mut from, mut to) = (moment, 0);
        for weeks in 1..=53 {
            to = moment.saturating_add(weeks * 7 * day::SECONDS);
            if is_changed(&to) {
                break;
            }
            from = to;
        }
        is_changed(&to).then(|| first_after(from, to, is_changed))
    }
}

/// The first moment after `from` at which `is_changed`, when it is so at `to`.
fn first_after(mut from: i64, mut to: i64, is_changed: impl Fn(&i64) -> bool) -> i64 {
    while to - from > 1 {
        let middle = from + (to - from) / 2;
        if is_changed(&middle) {
            to = middle;
        } else {
            from = middle;
        }
    }
    to
}

#[cfg(test)]
mod tests;
