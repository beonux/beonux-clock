// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Whatever a person types is a right time, a right length and a city of the list, or nothing.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![no_main]

use beonux_clock::book::NAME;
use beonux_clock::{city, words};
use libfuzzer_sys::fuzz_target;

fn check(name: &str) {
    assert_eq!(words::tidy(name, NAME), name, "it is tidy already");
}

fuzz_target!(|typed: &str| {
    if let Some((minute, name)) = words::time(typed) {
        assert!(minute < 1440);
        check(&name);
    }
    if let Some((seconds, name)) = words::length(typed) {
        assert!((1..=words::LONGEST).contains(&seconds));
        check(&name);
    }
    // The first line is typed, and the others are the list of the cities.
    let (line, table) = typed.split_once('\n').unwrap_or((typed, ""));
    let cities = city::read(table);
    for city in &cities {
        assert!(city::is_zone(&city.zone));
        assert!(city.place.north.abs() <= 90.0 && city.place.east.abs() <= 180.0);
    }
    let found = city::matches(&cities, line, |city| city::name(&city.zone));
    assert!(found.len() <= cities.len());
});
