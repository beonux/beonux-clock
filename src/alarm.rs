// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Alarms: a time, some days, a name and a sound.

use crate::day::weekday;
use crate::zone::Zone;

/// How many seconds later "9 minutes more" rings.
pub const MORE: i64 = 9 * 60;
/// An alarm that is later than this, as the computer was off, only leaves a note.
pub const LATE: i64 = 15 * 60;

/// Days of the week on which an alarm rings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Days(u8);

impl Days {
    /// None: the alarm rings once.
    pub const ONCE: Self = Self(0);

    /// The days whose bits are set, Monday first. Other bits do not count.
    pub fn from_bits(bits: u8) -> Self {
        Self(bits & 0x7f)
    }

    /// One bit for each day, Monday first.
    pub fn bits(self) -> u8 {
        self.0
    }

    /// Whether `day` is one of them, where 0 is Monday.
    pub fn has(self, day: u8) -> bool {
        self.0 >> day & 1 == 1
    }

    /// The same days, but with this one turned round.
    #[must_use]
    pub fn toggled(self, day: u8) -> Self {
        Self::from_bits(self.0 ^ (1 << (day % 7)))
    }
}

/// One alarm.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alarm {
    /// A number of its own.
    pub id: u32,
    /// Minutes after midnight, by the clock of the computer.
    pub minute: u16,
    /// The days on which it rings.
    pub days: Days,
    /// Whether it rings at all.
    pub on: bool,
    /// The name that the person gave, or none.
    pub name: String,
    /// The short name of the sound.
    pub sound: String,
    /// When it rings again, after "9 minutes more".
    pub again: Option<i64>,
}

impl Alarm {
    /// When it rings the next time after `now`.
    pub fn next(&self, now: i64, zone: &Zone) -> Option<i64> {
        if !self.on {
            return None;
        }
        let today = zone.local(now).0;
        let rings = |day: i64| self.days == Days::ONCE || self.days.has(weekday(day));
        // Eight days: today may be over, and one day may leave out the hour.
        let planned = (today..today + 9)
            .filter(|&day| rings(day))
            .map(|day| zone.moment(day, i64::from(self.minute) * 60))
            .find(|&moment| moment > now);
        let again = self.again.filter(|&again| again > now);
        planned.into_iter().chain(again).min()
    }

    /// Ring once more in nine minutes.
    pub fn snooze(&mut self, now: i64) {
        self.on = true;
        self.again = Some(now + MORE);
    }

    /// End the ringing. An alarm without days has done its work.
    pub fn stop(&mut self) {
        self.again = None;
        self.on = self.days != Days::ONCE;
    }

    /// Turn it on or off.
    pub fn switch(&mut self, on: bool) {
        self.again = None;
        self.on = on;
    }
}

/// The alarms that were to ring after `before` and until `now`, each with its moment.
pub fn due<'a>(alarms: &'a [Alarm], before: i64, now: i64, zone: &Zone) -> Vec<(i64, &'a Alarm)> {
    let mut due: Vec<_> = alarms
        .iter()
        .filter_map(|alarm| Some((alarm.next(before, zone)?, alarm)))
        .filter(|found| found.0 <= now)
        .collect();
    due.sort_by_key(|found| (found.0, found.1.id));
    due
}

/// The alarm that rings first after `now`, and when.
pub fn first<'a>(alarms: &'a [Alarm], now: i64, zone: &Zone) -> Option<(i64, &'a Alarm)> {
    let each = alarms
        .iter()
        .filter_map(|alarm| Some((alarm.next(now, zone)?, alarm)));
    each.min_by_key(|found| (found.0, found.1.id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::day::SECONDS;

    /// Thursday, 31 December 2026, 08:12 in London.
    const NOW: i64 = 20_818 * SECONDS + 8 * 3600 + 12 * 60;

    fn alarm(id: u32, minute: u16, days: u8) -> Alarm {
        Alarm {
            id,
            minute,
            days: Days::from_bits(days),
            on: true,
            name: String::new(),
            sound: "bell".into(),
            again: None,
        }
    }

    fn london() -> Zone {
        Zone::from_rule("GMT0BST,M3.5.0/1,M10.5.0").unwrap()
    }

    #[test]
    fn an_alarm_rings_on_its_next_day() {
        let zone = london();
        let hours = |alarm: Alarm| (alarm.next(NOW, &zone).unwrap() - NOW) as f64 / 3600.0;
        assert_eq!(hours(alarm(1, 420, 0b001_1111)), 22.8, "Friday");
        assert_eq!(hours(alarm(1, 510, 0b010_0000)), 48.3, "Saturday");
        assert_eq!(hours(alarm(1, 510, 0)), 0.3, "once, today");
        assert_eq!(hours(alarm(1, 420, 0)), 22.8, "once, tomorrow");
        assert_eq!(
            hours(alarm(1, 492, 0b000_1000)),
            168.0,
            "this minute is over, so in a week"
        );
    }

    #[test]
    fn an_alarm_that_is_off_never_rings() {
        let mut off = alarm(1, 420, 0x7f);
        off.switch(false);
        assert_eq!(off.next(NOW, &london()), None);
        assert!(first(&[off], NOW, &london()).is_none());
    }

    #[test]
    fn nine_minutes_more_come_before_the_next_day() {
        let mut daily = alarm(1, 492, 0x7f);
        daily.snooze(NOW);
        assert_eq!(daily.next(NOW, &london()), Some(NOW + 540));
        assert_eq!(daily.next(NOW + 540, &london()), Some(NOW + SECONDS));
        daily.stop();
        assert_eq!((daily.on, daily.again), (true, None));
        let mut once = alarm(1, 492, 0);
        once.stop();
        assert!(!once.on);
        once.snooze(NOW);
        assert_eq!(once.next(NOW, &london()), Some(NOW + 540));
    }

    #[test]
    fn an_alarm_in_the_hour_that_is_left_out_still_rings() {
        // On Sunday, 29 March 2026, London goes from 01:00 to 02:00.
        let before = 20_541 * SECONDS;
        let rings = alarm(1, 90, 0b100_0000).next(before, &london()).unwrap();
        assert_eq!(london().local(rings), (20_541, 9000));
    }

    #[test]
    fn alarms_that_were_missed_come_in_their_order() {
        let alarms = [
            alarm(3, 500, 0),
            alarm(2, 495, 0),
            alarm(1, 500, 0),
            alarm(4, 600, 0),
        ];
        let late = due(&alarms, NOW, NOW + 600, &london());
        let ids: Vec<_> = late.iter().map(|found| found.1.id).collect();
        assert_eq!(ids, [2, 1, 3]);
        assert_eq!(first(&alarms, NOW, &london()).unwrap().1.id, 2);
    }

    #[test]
    fn a_day_turned_twice_is_as_before() {
        for day in 0..7 {
            let days = Days::from_bits(0b101_0101);
            assert_ne!(days.toggled(day).has(day), days.has(day));
            assert_eq!(days.toggled(day).toggled(day), days);
        }
        assert_eq!(Days::from_bits(0xff).bits(), 0x7f);
    }
}
