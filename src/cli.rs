// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The command `beonux-clock`.

use std::io::Write;
use std::process::ExitCode;
use std::time::Duration;

use crate::book::Book;
use crate::plan::{plan, run as run_one};
use crate::status::{json, lasting};
use crate::system::{now, Listener, Places};

const HELP: &str = "\
The Clock of Beonux: world times, alarms, timers and a stopwatch.

Usage: beonux-clock status --json     everything as one line of JSON
       beonux-clock status --follow   the same, and again after each change
       beonux-clock plan              ask systemd for the next ring
       beonux-clock --version
       beonux-clock --help

A moment is counted in seconds since 1970, or in milliseconds where the name
of the number ends with _ms.
";

/// A sleeping computer does not count while it sleeps, so nobody waits longer
/// than this before looking at the clock again.
const LONGEST: Duration = Duration::from_secs(60);

/// Do what the words after the name of the program say.
pub fn run(words: &[String], out: &mut dyn Write) -> ExitCode {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let places = Places::new(|name| std::env::var_os(name));
    let done = match words[..] {
        ["--help" | "-h"] => out.write_all(HELP.as_bytes()),
        ["--version" | "-V"] => writeln!(out, "beonux-clock {}", env!("CARGO_PKG_VERSION")),
        ["status", "--json"] => places
            .book()
            .and_then(|book| writeln!(out, "{}", line(&places, &book))),
        ["status", "--follow"] => follow(&places, out),
        ["plan"] => plan(&places, now(), false, &mut run_one),
        _ => {
            eprint!("{HELP}");
            return ExitCode::from(2);
        }
    };
    ended(done)
}

/// How the program ends.
fn ended(done: std::io::Result<()>) -> ExitCode {
    match done {
        Ok(()) => ExitCode::SUCCESS,
        // Whoever read the lines has had enough of them.
        Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("beonux-clock: {error}");
            ExitCode::FAILURE
        }
    }
}

fn line(places: &Places, book: &Book) -> String {
    json(book, now(), &places.home_zone(), &places.cities(book))
}

/// How long nothing changes by itself: until the next ring, at most a minute.
fn quiet(places: &Places, book: &Book) -> Duration {
    let now = now();
    let next = book.next(now, &places.home_zone());
    let until = next.map_or(LONGEST, |next| {
        Duration::from_millis(
            next.saturating_mul(1000)
                .saturating_sub(now)
                .max(0)
                .unsigned_abs(),
        )
    });
    until.min(LONGEST)
}

/// Print a line at once and then after each change, until nobody reads any more.
fn follow(places: &Places, out: &mut dyn Write) -> std::io::Result<()> {
    let listener = Listener::new(places)?;
    let mut before = None;
    loop {
        let book = places.book()?;
        let line = line(places, &book);
        let now = Some(lasting(&line));
        if now != before {
            writeln!(out, "{line}").and_then(|()| out.flush())?;
            before = now;
        }
        listener.wait(quiet(places, &book));
    }
}
