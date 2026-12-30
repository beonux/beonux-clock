// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! How long a person waits who has as many alarms, timers and cities as there is
//! room for. It needs a screen, such as that of xvfb-run.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[allow(dead_code)]
#[path = "../tests/support/stage.rs"]
mod stage;

use std::rc::Rc;
use std::time::{Duration, Instant};

use beonux_clock::alarm::Days;
use beonux_clock::book::{Book, MOST};
use beonux_clock::{city, watch};
use beonux_clock_app::window::Window;
use gtk::prelude::*;

use stage::{until, Stage};

const SIZE: (i32, i32) = (770, 476);
const PAGES: [&str; 4] = ["world", "alarms", "timers", "stopwatch"];

fn main() {
    gtk::init().expect("a screen, such as that of xvfb-run");
    beonux_clock_app::program::install_the_style();
    let stage = Stage::with("bench", "en_GB.UTF-8", fill);
    // Each page makes its rows when it is shown for the first time.
    for page in PAGES {
        time(&format!("open the window at {page}"), 500, 9, || {
            let start = Instant::now();
            let window = opened(&stage, page);
            let took = start.elapsed();
            window.window.close();
            took
        });
    }
    let window = opened(&stage, PAGES[0]);
    for (at, page) in PAGES.into_iter().enumerate() {
        time(&format!("go to {page}"), 50, 15, || {
            show(&window, PAGES[(at + 1) % PAGES.len()]);
            let start = Instant::now();
            show(&window, page);
            start.elapsed()
        });
    }
}

/// A book without room for one more of anything.
fn fill(book: &mut Book, now: i64) {
    let table = std::fs::read_to_string("/usr/share/zoneinfo/zone.tab").unwrap();
    for one in city::read(&table).iter().take(MOST) {
        book.add_city(&one.zone);
    }
    for at in 0..MOST {
        let minute = u16::try_from(at * 14).unwrap();
        let id = book.add_alarm(minute, &format!("Alarm {at}")).unwrap();
        book.alarm(id).unwrap().days = Days::from_bits(0b001_1111);
        let seconds = 3600 + u32::try_from(at).unwrap();
        book.add_timer(seconds, &format!("Timer {at}"), now)
            .unwrap();
    }
    book.watch.since = Some(now);
    let rounds = i64::try_from(watch::MOST).unwrap();
    book.watch.marks = (0..rounds).map(|round| round * round).collect();
    assert_eq!((book.cities.len(), book.timers.len()), (MOST, MOST));
}

/// The window at a page, when a person can see it.
fn opened(stage: &Stage, page: &str) -> Rc<Window> {
    let window = stage.clock.window();
    window.window.set_default_size(SIZE.0, SIZE.1);
    window.go(page);
    window.window.present();
    until("the window is there", || {
        window.window.width() > 0 && window.frame.all.is_mapped()
    });
    window
}

/// Go there, and let GTK put everything into its place.
fn show(window: &Window, page: &str) {
    window.go(page);
    let all = &window.frame.all;
    all.measure(gtk::Orientation::Vertical, SIZE.0);
    all.allocate(SIZE.0, SIZE.1, -1, None);
}

/// The middle of these runs, in milliseconds. The computers of the CI are slow and shared.
fn time(name: &str, limit: u64, count: usize, step: impl FnMut() -> Duration) {
    let mut runs: Vec<Duration> = std::iter::repeat_with(step).take(count).collect();
    runs.sort_unstable();
    let slow = 1 + 4 * u64::from(std::env::var_os("CI").is_some());
    let middle = runs[count / 2];
    println!("{name:<32} {middle:>9.2?}   limit {limit} ms");
    assert!(
        middle < Duration::from_millis(limit * slow),
        "{name} is too slow"
    );
}
