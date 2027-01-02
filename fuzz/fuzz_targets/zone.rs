// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! No zone file and no rule stops the program, and what is read keeps the order of time.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![no_main]

use beonux_clock::day::{Date, SECONDS};
use beonux_clock::zone::Zone;
use libfuzzer_sys::fuzz_target;

/// The first and the last moment that the state file can name, and some between them.
const MOMENTS: [i64; 7] = [
    -(1 << 45),
    -2_208_988_800,
    -1,
    0,
    1_774_746_000,
    4_102_444_800,
    1 << 45,
];

fn check(zone: &Zone) {
    for moment in MOMENTS {
        let (day, second) = zone.local(moment);
        assert!((0..SECONDS).contains(&second));
        assert_eq!(Date::from_number(day).number(), day);
        // Clocks that show this showed it at a moment no further away than they can be changed.
        assert!((zone.moment(day, second) - moment).abs() <= 8 * SECONDS);
        if let Some(change) = zone.next_change(moment) {
            assert!(change > moment);
            assert_ne!(zone.at(change).offset, zone.at(change - 1).offset);
        }
    }
}

fuzz_target!(|file: &[u8]| {
    let rule = std::str::from_utf8(file).ok().and_then(Zone::from_rule);
    Zone::read(file).iter().chain(&rule).for_each(check);
});
