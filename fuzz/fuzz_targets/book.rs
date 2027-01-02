// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! No state file stops the program, and what was read is written and read again without a change.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![no_main]

use beonux_clock::book::{Book, MOST};
use beonux_clock::status::{json, lasting};
use beonux_clock::zone::Zone;
use libfuzzer_sys::fuzz_target;

/// 31 December 2026, 08:12.
const NOW: i64 = 1_798_704_720_000;

fuzz_target!(|text: &str| {
    let mut book = Book::read(text);
    assert!(
        book.alarms
            .len()
            .max(book.timers.len())
            .max(book.cities.len())
            <= MOST
    );
    assert_eq!(Book::read(&book.text()), book);
    let zone = Zone::from_rule("GMT0BST,M3.5.0/1,M10.5.0").expect("a right rule");
    let line = json(&book, NOW, &zone, &[]);
    assert!(!line.contains(char::is_control));
    assert!(lasting(&line).len() < line.len());
    book.wake(NOW, &zone);
    assert!(book.wake(NOW, &zone).is_empty(), "nothing rings twice");
    assert!(book.next(NOW, &zone).is_none_or(|next| next * 1000 > NOW));
});
