// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The state of the clock as JSON, for the bar and for other programs.
//!
//! Each time is given as the moment itself, so a program that shows it can
//! count down without asking again.

use crate::book::Book;
use crate::city::{self, City};
use crate::sun::{sun, Sun};
use crate::timer::State;
use crate::zone::Zone;

/// A text between quotation marks.
fn quoted(text: &str) -> String {
    let mut quoted = String::from('"');
    for letter in text.chars() {
        match letter {
            '"' | '\\' => quoted.extend(['\\', letter]),
            letter if letter.is_control() => quoted += &format!("\\u{:04x}", u32::from(letter)),
            letter => quoted.push(letter),
        }
    }
    quoted + "\""
}

fn or_null(number: Option<i64>) -> String {
    number.map_or("null".into(), |number| number.to_string())
}

/// Hours and minutes, such as `08:12`.
pub fn clock(second: i64) -> String {
    format!("{:02}:{:02}", second / 3600, second / 60 % 60)
}

fn one_city(city: &City, zone: &Zone, now: i64, home: &Zone) -> String {
    let (day, second) = zone.local(now);
    let (rise, set, is_day) = match sun(city.place, day) {
        Sun::Rises(rise, set) => (Some(rise), Some(set), (rise..set).contains(&now)),
        Sun::Up => (None, None, true),
        Sun::Down => (None, None, false),
    };
    format!(
        "{{\"zone\":{},\"city\":{},\"country\":{},\"offset\":{},\"offset_until\":{},\"time\":\"{}\",\
         \"day\":{},\"sunrise\":{},\"sunset\":{},\"is_day\":{is_day}}}",
        quoted(&city.zone),
        quoted(&city::name(&city.zone)),
        quoted(&city.country),
        zone.at(now).offset,
        or_null(zone.next_change(now)),
        clock(second),
        day - home.local(now).0,
        or_null(rise),
        or_null(set),
    )
}

/// Everything as one line of JSON. `now` is in milliseconds.
pub fn json(book: &Book, now: i64, home: &Zone, cities: &[(City, Zone)]) -> String {
    let second = now.div_euclid(1000);
    let next =
        crate::alarm::first(&book.alarms, second, home).map_or("null".into(), |(at, alarm)| {
            let (id, name, time) = (alarm.id, quoted(&alarm.name), clock(home.local(at).1));
            format!("{{\"id\":{id},\"name\":{name},\"at\":{at},\"time\":\"{time}\"}}")
        });
    let timers = book.timers.iter().map(|timer| {
        let (state, end) = match timer.state {
            State::Runs(_) if timer.is_over(now) => ("over", None),
            State::Runs(end) => ("runs", Some(end)),
            State::Paused(_) => ("paused", None),
        };
        // What is left of one that runs changes all the time, so its end is given instead.
        let left = (state == "paused").then(|| timer.left(now));
        format!(
            "{{\"id\":{},\"name\":{},\"state\":\"{state}\",\"length_ms\":{},\"end_ms\":{},\"left_ms\":{}}}",
            timer.id,
            quoted(&timer.name),
            timer.length,
            or_null(end),
            or_null(left)
        )
    });
    let cities = cities
        .iter()
        .map(|(city, zone)| one_city(city, zone, second, home));
    format!(
        "{{\"version\":1,\"now\":{second},\"next_alarm\":{next},\"timers\":[{}],\
         \"stopwatch\":{{\"since_ms\":{},\"before_ms\":{}}},\"cities\":[{}]}}",
        timers.collect::<Vec<_>>().join(","),
        or_null(book.watch.since),
        book.watch.before,
        cities.collect::<Vec<_>>().join(","),
    )
}

/// The same line without the parts that say what time it is. When this is as
/// before, nothing has happened.
pub fn lasting(line: &str) -> String {
    let rest = line
        .split_once("\"next_alarm\"")
        .map_or(line, |parts| parts.1);
    let mut parts = rest.split("\"time\":\"");
    let first = parts.next().unwrap_or_default().to_owned();
    parts.fold(first, |all, part| all + part.get(5..).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::day::SECONDS;
    use crate::sun::Place;

    const NOW: i64 = 20_818 * SECONDS + 8 * 3600 + 12 * 60;

    fn city(zone: &str, north: f64, east: f64) -> City {
        City {
            zone: zone.into(),
            country: "XX".into(),
            place: Place { north, east },
        }
    }

    #[test]
    fn an_empty_clock_says_so() {
        let line = json(&Book::default(), NOW * 1000, &Zone::universal(), &[]);
        assert_eq!(
            line,
            format!(
                "{{\"version\":1,\"now\":{NOW},\"next_alarm\":null,\"timers\":[],\
                 \"stopwatch\":{{\"since_ms\":null,\"before_ms\":0}},\"cities\":[]}}"
            )
        );
    }

    #[test]
    fn the_bar_gets_each_moment() {
        let mut book = Book::default();
        book.add_alarm(420, "Say \"up\" \\ now").unwrap();
        for length in [300, 600, 1] {
            book.add_timer(length, "Tea", (NOW - 1) * 1000).unwrap();
        }
        book.timer(3).unwrap().toggle(NOW * 1000);
        let line = json(&book, NOW * 1000, &Zone::universal(), &[]);
        let alarm = format!(
            "{{\"id\":1,\"name\":\"Say \\\"up\\\" \\\\ now\",\"at\":{},\"time\":\"07:00\"}}",
            NOW + 82_080
        );
        assert!(line.contains(&alarm), "{line}");
        let end = (NOW + 299) * 1000;
        assert!(line.contains(&format!(
            "\"state\":\"runs\",\"length_ms\":300000,\"end_ms\":{end},\"left_ms\":null"
        )));
        assert!(line.contains(
            "\"state\":\"paused\",\"length_ms\":600000,\"end_ms\":null,\"left_ms\":599000"
        ));
        assert!(
            line.contains("\"state\":\"over\",\"length_ms\":1000,\"end_ms\":null,\"left_ms\":null")
        );
        assert_eq!(quoted("a\u{1}b"), "\"a\\u0001b\"");
    }

    #[test]
    fn a_city_says_its_time_its_day_and_its_sun() {
        let home = Zone::from_rule("GMT0BST,M3.5.0/1,M10.5.0").unwrap();
        let tokyo = (
            city("Asia/Tokyo", 35.69, 139.69),
            Zone::from_rule("JST-9").unwrap(),
        );
        let north = (
            city("Arctic/Longyearbyen", 78.0, 16.0),
            Zone::from_rule("CET-1").unwrap(),
        );
        let south = (
            city("Antarctica/McMurdo", -77.8, 166.6),
            Zone::from_rule("NZST-12").unwrap(),
        );
        let line = json(
            &Book::default(),
            (NOW + 12 * 3600) * 1000,
            &home,
            &[tokyo, north, south],
        );
        assert!(line.contains("\"city\":\"Tokyo\",\"country\":\"XX\",\"offset\":32400,\"offset_until\":null,\"time\":\"05:12\",\"day\":1,"));
        assert!(line.contains(
            "\"time\":\"21:12\",\"day\":0,\"sunrise\":null,\"sunset\":null,\"is_day\":false"
        ));
        assert!(line.contains("\"sunrise\":null,\"sunset\":null,\"is_day\":true"));
    }

    #[test]
    fn only_something_that_happens_changes_the_lasting_part() {
        let zone = Zone::from_rule("JST-9").unwrap();
        let cities = [(city("Asia/Tokyo", 35.69, 139.69), zone)];
        let mut book = Book::default();
        let line =
            |book: &Book, now: i64| lasting(&json(book, now * 1000, &Zone::universal(), &cities));
        let before = line(&book, NOW);
        assert_eq!(line(&book, NOW + 60), before, "a minute has passed");
        assert_ne!(
            line(&book, NOW + 3600 * 8),
            before,
            "the sun has set and the day is over"
        );
        book.add_timer(5, "", NOW * 1000);
        assert_ne!(line(&book, NOW), before);
        assert_eq!(lasting(""), "");
    }
}
