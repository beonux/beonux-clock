// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! How long each public step takes with as many alarms, timers and cities as
//! there is room for. `make bench` fails when one is slower than its limit.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_clock::book::{Book, MOST};
use beonux_clock::city::{self, City};
use beonux_clock::day::Date;
use beonux_clock::status::{json, lasting};
use beonux_clock::sun::{sun, Place};
use beonux_clock::zone::Zone;
use beonux_clock::{alarm, watch, words};
use std::hint::black_box;
use std::time::{Duration, Instant};

/// 31 December 2026, 08:12.
const NOW: i64 = 1_798_704_720;
const LONDON: &str = "GMT0BST,M3.5.0/1,M10.5.0";

/// The middle of 31 runs of 100 rounds each, for one round. The computers of
/// the CI are slow and shared, so the limit is five times as high there.
fn time<T>(name: &str, limit: Duration, mut step: impl FnMut() -> T) {
    let mut runs: Vec<Duration> = (0..31)
        .map(|_| {
            let start = Instant::now();
            for _ in 0..100 {
                black_box(step());
            }
            start.elapsed() / 100
        })
        .collect();
    runs.sort_unstable();
    let is_shared = std::env::var_os("CI").is_some();
    let limit = if is_shared { limit * 5 } else { limit };
    println!("{name:<38} {:>10.2?}   limit {limit:?}", runs[15]);
    assert!(runs[15] < limit, "{name} is too slow");
}

/// A book without room for one more of anything.
fn full() -> Book {
    let mut book = Book::default();
    for at in 0..MOST {
        let minute = (at * 14) as u16;
        let id = book.add_alarm(minute, "Get up").expect("there is room");
        for day in 0..5 {
            let alarm = book.alarm(id).expect("it was just added");
            alarm.days = alarm.days.toggled(day);
        }
        let length = 60 * (at as u32 + 1);
        book.add_timer(length, "Tea", NOW * 1000);
        book.add_city(&format!("Area/City_{at}"));
    }
    book.watch.since = Some(NOW * 1000);
    book.watch.marks = (0..watch::MOST as i64).map(|round| round * 1000).collect();
    book
}

/// As many cities as the system knows, 418.
fn table() -> String {
    let line = |at| format!("XX\t+5130+00007\tArea/City_{at}\tremark\n");
    (0..418).map(line).collect()
}

fn us(limit: u64) -> Duration {
    Duration::from_micros(limit)
}

fn time_the_calendar(zone: &Zone) {
    let today = zone.local(NOW).0;
    let london = Place {
        north: 51.5,
        east: -0.1,
    };
    time("day of the calendar and back", us(1), || {
        Date::from_number(black_box(today)).number()
    });
    time("read the rule of a zone", us(2), || Zone::from_rule(LONDON));
    time("what clocks show at a moment", us(2), || {
        zone.at(black_box(NOW))
    });
    time("the next change of the clocks", us(30), || {
        zone.next_change(NOW)
    });
    time("sunrise and sunset", us(2), || sun(london, today));
}

fn time_the_typing(cities: &[City]) {
    time("understand a typed time", us(2), || {
        words::time("7:30 Get up")
    });
    time("understand a typed length", us(2), || {
        words::length("1 h 30 min tea")
    });
    time("find a city", us(500), || {
        city::matches(cities, "city 41", |city| city::name(&city.zone)).len()
    });
}

fn time_the_book(book: &Book, zone: &Zone) {
    let text = book.text();
    time("the next of 99 alarms", us(500), || {
        alarm::first(&book.alarms, NOW, zone).map(|found| found.0)
    });
    time("the pace of 999 rounds", us(20), || book.watch.paces());
    time("read the state file", us(1000), || Book::read(&text));
    time("write the state file", us(1000), || book.text());
}

fn time_the_state(book: &Book, zone: &Zone, cities: &[City]) {
    let known: Vec<(City, Zone)> = cities[..MOST]
        .iter()
        .map(|city| (city.clone(), zone.clone()))
        .collect();
    let line = json(book, NOW * 1000, zone, &known);
    time("the state as JSON, with 99 cities", us(4000), || {
        json(book, NOW * 1000, zone, &known)
    });
    time("what lasts of the JSON", us(50), || lasting(&line));
}

fn main() {
    let zone = Zone::from_rule(LONDON).expect("a right rule");
    let list = table();
    let cities = city::read(&list);
    let book = full();
    time_the_calendar(&zone);
    time("read the list of 418 cities", us(1000), || {
        city::read(&list)
    });
    time_the_typing(&cities);
    time_the_book(&book, &zone);
    time_the_state(&book, &zone, &cities);
}
