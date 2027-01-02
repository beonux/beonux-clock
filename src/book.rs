// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! What the clock remembers: alarms, timers, the stopwatch and the cities.
//!
//! It is one short text file, with one thing in each line. A line that is not
//! understood is left out, so a damaged file costs that line and nothing else.

use crate::alarm::{self, Alarm, Days, LATE};
use crate::city::is_zone;
use crate::timer::{State, Timer};
use crate::watch::{self, Watch};
use crate::words::tidy;
use crate::zone::Zone;

/// The most alarms, timers and cities, each.
pub const MOST: usize = 99;
/// The longest name, in letters.
pub const NAME: usize = 60;
/// The sound of a new alarm.
pub const SOUND: &str = "bell";

/// So many lengths of the last timers are kept.
pub const RECENT: usize = 8;

/// A timer that a person has started before, and can start again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recent {
    /// How long it runs, in seconds.
    pub seconds: u32,
    /// The name of its sound, one word.
    pub sound: String,
    /// The name that the person gave, or none.
    pub name: String,
}

/// Everything the clock remembers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Book {
    /// The alarms, in the order in which they were made.
    pub alarms: Vec<Alarm>,
    /// The timers that run or stand still.
    pub timers: Vec<Timer>,
    /// The last timers that were started, the newest first. No two have the same length and name.
    pub recent: Vec<Recent>,
    /// The stopwatch.
    pub watch: Watch,
    /// The zones of the cities, in the order of the page.
    pub cities: Vec<String>,
    /// Until when alarms and timers have been looked at, in milliseconds.
    pub seen: i64,
}

/// Something that a person must hear.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ring {
    /// An alarm, by its number, and whether it is too late to ring.
    Alarm(u32, bool),
    /// A timer that has come to its end, by its number.
    Timer(u32),
}

/// Take the first word of `line`, and leave the rest.
fn word<'a>(line: &mut &'a str) -> Option<&'a str> {
    let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
    *line = rest;
    (!word.is_empty()).then_some(word)
}

fn number<T: std::str::FromStr>(line: &mut &str) -> Option<T> {
    word(line)?.parse().ok()
}

/// A moment in milliseconds within a million years, so that no sum is too large.
fn moment(line: &mut &str) -> Option<i64> {
    number(line).filter(|moment: &i64| moment.unsigned_abs() < 1 << 55)
}

fn on_or_off(line: &mut &str) -> Option<bool> {
    match word(line)? {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    }
}

/// When an alarm rings again, or `-` when it does not.
fn again(line: &mut &str) -> Option<Option<i64>> {
    match word(line)? {
        "-" => Some(None),
        text => moment(&mut &*text).map(Some),
    }
}

/// The sound of an alarm or a timer. It is one word, as the name begins after it.
fn sound(line: &mut &str) -> Option<String> {
    let sound = tidy(word(line)?, 20).replace(' ', "-");
    (!sound.is_empty()).then_some(sound)
}

fn alarm(line: &mut &str) -> Option<Alarm> {
    Some(Alarm {
        id: number(line)?,
        minute: number(line).filter(|&minute: &u16| minute < 1440)?,
        days: Days::from_bits(number(line)?),
        on: on_or_off(line)?,
        again: again(line)?,
        sound: sound(line)?,
        name: tidy(line, NAME),
    })
}

fn timer(line: &mut &str) -> Option<Timer> {
    let id = number(line)?;
    let length = moment(line).filter(|length| (1..=crate::timer::LONGEST).contains(length))?;
    let how = word(line)?;
    let value = moment(line)?;
    let state = match how {
        "runs" => State::Runs(value),
        "paused" => State::Paused(value.clamp(0, crate::timer::LONGEST)),
        _ => return None,
    };
    Some(Timer {
        id,
        length,
        state,
        sound: sound(line)?,
        name: tidy(line, NAME),
    })
}

fn recent(line: &mut &str) -> Option<Recent> {
    let longest = (crate::timer::LONGEST / 1000) as u32;
    Some(Recent {
        seconds: number(line).filter(|seconds| (1..=longest).contains(seconds))?,
        sound: sound(line)?,
        name: tidy(line, NAME),
    })
}

fn alarm_line(alarm: &Alarm) -> String {
    let on = if alarm.on { "on" } else { "off" };
    let again = alarm.again.map_or("-".into(), |again| again.to_string());
    let (id, minute, days) = (alarm.id, alarm.minute, alarm.days.bits());
    let (sound, name) = (&alarm.sound, &alarm.name);
    format!("alarm {id} {minute} {days} {on} {again} {sound} {name}\n")
}

fn timer_line(timer: &Timer) -> String {
    let (how, value) = match timer.state {
        State::Runs(end) => ("runs", end),
        State::Paused(left) => ("paused", left),
    };
    let (id, length, sound, name) = (timer.id, timer.length, &timer.sound, &timer.name);
    format!("timer {id} {length} {how} {value} {sound} {name}\n")
}

impl Book {
    /// Read the text of [`Book::text`].
    pub fn read(text: &str) -> Self {
        let mut book = Self::default();
        for line in text.lines() {
            book.take(line);
        }
        book
    }

    /// Take one line in. Nothing comes back when it was not understood.
    fn take(&mut self, mut line: &str) -> Option<()> {
        let line = &mut line;
        match word(line)? {
            "alarm" => self.take_alarm(line),
            "timer" => self.take_timer(line),
            "city" => {
                self.add_city(line);
                Some(())
            }
            "recent" => self.take_recent(line),
            "seen" => self.take_seen(line),
            "watch" => self.take_watch(line),
            "round" => self.take_round(line),
            _ => None,
        }
    }

    fn take_alarm(&mut self, line: &mut &str) -> Option<()> {
        let new = alarm(line)?;
        if self.alarms.len() < MOST && self.alarms.iter().all(|old| old.id != new.id) {
            self.alarms.push(new);
        }
        Some(())
    }

    fn take_timer(&mut self, line: &mut &str) -> Option<()> {
        let new = timer(line)?;
        if self.timers.len() < MOST && self.timers.iter().all(|old| old.id != new.id) {
            self.timers.push(new);
        }
        Some(())
    }

    fn take_recent(&mut self, line: &mut &str) -> Option<()> {
        let new = recent(line)?;
        let is_new = |old: &Recent| (old.seconds, &old.name) != (new.seconds, &new.name);
        if self.recent.len() < RECENT && self.recent.iter().all(is_new) {
            self.recent.push(new);
        }
        Some(())
    }

    fn take_seen(&mut self, line: &mut &str) -> Option<()> {
        self.seen = moment(line)?;
        Some(())
    }

    fn take_watch(&mut self, line: &mut &str) -> Option<()> {
        self.watch.before = moment(line)?.max(0);
        self.watch.since = moment(line);
        Some(())
    }

    fn take_round(&mut self, line: &mut &str) -> Option<()> {
        let mark = moment(line)?;
        let marks = &mut self.watch.marks;
        if marks.len() < watch::MOST && mark >= marks.last().copied().unwrap_or(0) {
            marks.push(mark);
        }
        Some(())
    }

    /// The text that [`Book::read`] understands.
    pub fn text(&self) -> String {
        let mut text = format!("seen {}\n", self.seen);
        for zone in &self.cities {
            text += &format!("city {zone}\n");
        }
        for alarm in &self.alarms {
            text += &alarm_line(alarm);
        }
        for timer in &self.timers {
            text += &timer_line(timer);
        }
        for one in &self.recent {
            text += &format!("recent {} {} {}\n", one.seconds, one.sound, one.name);
        }
        let since = self
            .watch
            .since
            .map_or(String::new(), |since| format!(" {since}"));
        text += &format!("watch {}{since}\n", self.watch.before);
        for mark in &self.watch.marks {
            text += &format!("round {mark}\n");
        }
        text
    }

    fn new_id(&self) -> u32 {
        let alarms = self.alarms.iter().map(|alarm| alarm.id);
        let ids = alarms.chain(self.timers.iter().map(|timer| timer.id));
        let last = ids.max().unwrap_or(0);
        last.checked_add(1).unwrap_or_else(|| {
            // Somebody has written the largest number there is into the file.
            let is_free = |id: &u32| {
                self.alarms.iter().all(|one| one.id != *id)
                    && self.timers.iter().all(|one| one.id != *id)
            };
            (1..).find(is_free).unwrap_or(last)
        })
    }

    /// Add an alarm that rings once. Its number comes back if there is room.
    pub fn add_alarm(&mut self, minute: u16, name: &str) -> Option<u32> {
        let id = self.new_id();
        (self.alarms.len() < MOST).then(|| {
            self.alarms.push(Alarm {
                id,
                minute: minute % 1440,
                days: Days::ONCE,
                on: true,
                name: tidy(name, NAME),
                sound: SOUND.into(),
                again: None,
            });
            id
        })
    }

    /// Start a timer of so many seconds. Its number comes back if there is room.
    pub fn add_timer(&mut self, seconds: u32, name: &str, now: i64) -> Option<u32> {
        let sound = crate::timer::SOUND.into();
        let name = name.into();
        self.start(
            Recent {
                seconds,
                sound,
                name,
            },
            now,
        )
    }

    /// Start a timer like this one, and remember it as the newest. Its number comes back if there
    /// is room.
    pub fn start(&mut self, mut like: Recent, now: i64) -> Option<u32> {
        let id = self.new_id();
        if self.timers.len() >= MOST {
            return None;
        }
        like.name = tidy(&like.name, NAME);
        let length = i64::from(like.seconds.max(1)) * 1000;
        let mut timer = Timer::new(id, like.name.clone(), length, now);
        timer.sound.clone_from(&like.sound);
        like.seconds = (timer.length / 1000) as u32;
        self.timers.push(timer);
        self.forget(&like);
        self.recent.insert(0, like);
        self.recent.truncate(RECENT);
        Some(id)
    }

    /// Take away what is remembered of a timer with this length and name.
    pub fn forget(&mut self, like: &Recent) {
        self.recent
            .retain(|old| (old.seconds, &old.name) != (like.seconds, &like.name));
    }

    /// Add a city, if it is not there and there is room.
    pub fn add_city(&mut self, zone: &str) {
        let is_new = is_zone(zone) && self.cities.iter().all(|old| old != zone);
        if is_new && self.cities.len() < MOST {
            self.cities.push(zone.to_owned());
        }
    }

    /// The alarm with this number.
    pub fn alarm(&mut self, id: u32) -> Option<&mut Alarm> {
        self.alarms.iter_mut().find(|alarm| alarm.id == id)
    }

    /// The timer with this number.
    pub fn timer(&mut self, id: u32) -> Option<&mut Timer> {
        self.timers.iter_mut().find(|timer| timer.id == id)
    }

    /// Take away the alarm or the timer with this number.
    pub fn remove(&mut self, id: u32) {
        self.alarms.retain(|alarm| alarm.id != id);
        self.timers.retain(|timer| timer.id != id);
    }

    /// Put back what was there `before` and has been taken away since.
    pub fn put_back(&mut self, before: &Self) {
        for alarm in &before.alarms {
            if self.alarm(alarm.id).is_none() {
                self.alarms.push(alarm.clone());
            }
        }
        for timer in &before.timers {
            if self.timer(timer.id).is_none() {
                self.timers.push(timer.clone());
            }
        }
        back(&mut self.cities, &before.cities);
        back(&mut self.recent, &before.recent);
    }

    /// What is to ring now, after it was looked at the last time. An alarm that
    /// rings once is off from then on, so it cannot ring twice.
    pub fn wake(&mut self, now: i64, home: &Zone) -> Vec<Ring> {
        // Somebody may have set the clock back. Then what was seen is not later than now.
        let before = self.seen.min(now);
        let due = alarm::due(
            &self.alarms,
            before.div_euclid(1000),
            now.div_euclid(1000),
            home,
        );
        let due: Vec<_> = due
            .into_iter()
            .map(|(when, alarm)| (when, alarm.id))
            .collect();
        let mut rings = Vec::new();
        for (when, id) in due {
            rings.push(Ring::Alarm(id, now.div_euclid(1000) - when > LATE));
            self.alarm(id).into_iter().for_each(Alarm::stop);
        }
        let ended = self.timers.iter().filter(|timer| timer.rings(before, now));
        rings.extend(ended.map(|timer| Ring::Timer(timer.id)));
        self.seen = now;
        rings
    }

    /// When something rings next, in seconds.
    pub fn next(&self, now: i64, home: &Zone) -> Option<i64> {
        let alarm = alarm::first(&self.alarms, now.div_euclid(1000), home).map(|found| found.0);
        let ends = self.timers.iter().filter_map(|timer| match timer.state {
            // The second in which it has ended, not the one before.
            State::Runs(end) if end > now => {
                Some(end.div_euclid(1000) + i64::from(end.rem_euclid(1000) > 0))
            }
            _ => None,
        });
        ends.chain(alarm).min()
    }
}

/// What is missing takes its old place again.
fn back<T: Clone + PartialEq>(now: &mut Vec<T>, before: &[T]) {
    for (at, one) in before.iter().enumerate() {
        if !now.contains(one) {
            now.insert(at.min(now.len()), one.clone());
        }
    }
}

#[cfg(test)]
mod tests;
